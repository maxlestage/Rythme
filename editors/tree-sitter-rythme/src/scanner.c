// The external scanner of the Rythme grammar: significant new lines and the
// literal parts of texts.
//
// A new line (or a `;`) ends a statement only where the grammar accepts the
// end of a statement: inside brackets the parser never asks for one, and the
// new line is then skipped like a space. It does not end anything either
// when the next line (past blank lines and comments) starts with an operator
// that continues the expression, as in src/parser.rs (`is_continuation`),
// or with `then`, `else` or `|` (an `if` or a `type` written on several
// lines).
//
// It also reads the names that end with `?` (`even?(4)`, `xs.empty?`), the
// word `unless` when it starts `unless condition then a else b` (it is
// followed, on its line, by the start of a value; `unless(x)` is a call), and
// the `do` of a `for` where the loop waits for it, which is then never the
// start of a block given to a call (`for x in f(y) do`), as in src/parser.rs.
//
// And a `-` or a `..` with a space before it that touches what follows
// (`[1 -2]`, `[a ..b]`): in a sequence it starts a new element, as in
// src/parser.rs (`Parser::splits`); the grammar decides where.

#include "tree_sitter/parser.h"

#include <stdbool.h>
#include <stdint.h>

enum TokenType { NEWLINE, STRING_CONTENT, ERROR_SENTINEL, PREDICATE, UNLESS, COMMAND, FOR_DO, SPACED_MINUS, SPACED_DOTS };

void *tree_sitter_rythme_external_scanner_create(void) { return NULL; }

void tree_sitter_rythme_external_scanner_destroy(void *payload) { (void)payload; }

unsigned tree_sitter_rythme_external_scanner_serialize(void *payload, char *buffer) {
  (void)payload;
  (void)buffer;
  return 0;
}

void tree_sitter_rythme_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {
  (void)payload;
  (void)buffer;
  (void)length;
}

static inline void advance(TSLexer *lexer) { lexer->advance(lexer, false); }

static inline void skip(TSLexer *lexer) { lexer->advance(lexer, true); }

static bool is_space(int32_t c) { return c == ' ' || c == '\t' || c == '\r' || c == '\f' || c == 0xFEFF; }

static bool is_word_char(int32_t c) {
  return c == '_' || (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c >= 0x80;
}

/// The built-in functions whose name ends with `?` (their Ruby names), without the `?`.
static const char *const PREDICATES[] = {"even", "odd", "include", "start_with", "end_with", "any", "all", "empty", "key", "casecmp"};

/// The keywords: never the name of a call without parentheses.
static const char *const KEYWORDS[] = {"fn",   "if",  "then", "else", "match", "for",   "end",   "do",    "type",
                                       "test", "use", "and",  "or",   "not",   "true",  "false", "unless"};

/// The words that cannot start the arguments of a call without parentheses.
static const char *const NOT_VALUES[] = {"then", "else", "end", "do", "and", "or", "type", "test", "use"};

static bool word_in(const char *word, const char *const *list, unsigned n) {
  for (unsigned i = 0; i < n; i++) {
    const char *p = list[i];
    unsigned j = 0;
    while (p[j] && p[j] == word[j]) {
      j++;
    }
    if (!p[j] && !word[j]) {
      return true;
    }
  }
  return false;
}

/// After the name of a statement (the token end is marked): a space, then,
/// on the same line, the start of a value? Then the name is called without
/// parentheses.
static bool command_follows(TSLexer *lexer) {
  if (lexer->lookahead != ' ' && lexer->lookahead != '\t') {
    return false;
  }
  while (lexer->lookahead == ' ' || lexer->lookahead == '\t') {
    advance(lexer);
  }
  int32_t c = lexer->lookahead;
  if (c == '"' || c == '[' || c == '(' || (c >= '0' && c <= '9') || (c >= 'A' && c <= 'Z')) {
    return true;
  }
  if (c == ':' || c == '-') {
    advance(lexer);
    int32_t n = lexer->lookahead;
    return n == '_' || (n >= 'a' && n <= 'z') || (n >= 'A' && n <= 'Z') || n >= 0x80 || (c == '-' && n >= '0' && n <= '9');
  }
  if (!(c == '_' || (c >= 'a' && c <= 'z') || c >= 0x80)) {
    return false;
  }
  char word[8];
  unsigned len = 0;
  while (is_word_char(lexer->lookahead)) {
    if (len < sizeof word - 1) {
      word[len] = lexer->lookahead < 0x80 ? (char)lexer->lookahead : '#';
    }
    len++;
    advance(lexer);
  }
  if (len >= sizeof word) {
    return true;
  }
  word[len] = 0;
  return !word_in(word, NOT_VALUES, sizeof NOT_VALUES / sizeof NOT_VALUES[0]);
}

/// After `async` (the token end is marked): ` fn name`? Then `async` starts
/// an `async fn` and is not called without parentheses (as in the parser).
static bool async_fn_follows(TSLexer *lexer) {
  while (lexer->lookahead == ' ' || lexer->lookahead == '\t') {
    advance(lexer);
  }
  if (lexer->lookahead != 'f') {
    return false;
  }
  advance(lexer);
  if (lexer->lookahead != 'n') {
    return false;
  }
  advance(lexer);
  if (lexer->lookahead != ' ' && lexer->lookahead != '\t') {
    return false;
  }
  while (lexer->lookahead == ' ' || lexer->lookahead == '\t') {
    advance(lexer);
  }
  int32_t c = lexer->lookahead;
  return c == '_' || (c >= 'a' && c <= 'z') || c >= 0x80;
}

/// A name at the lexer's position: `even?` (a name directly followed by `?`,
/// which is a part of it when `(` follows directly or when it is a built-in
/// name), the keyword `unless`, or the name of a call without parentheses.
static bool scan_name(TSLexer *lexer, const bool *valid_symbols) {
  char name[32];
  unsigned len = 0;
  int32_t c = lexer->lookahead;
  if (!(c == '_' || (c >= 'a' && c <= 'z') || c >= 0x80)) {
    return false;
  }
  while (is_word_char(lexer->lookahead)) {
    if (len < sizeof name - 1) {
      name[len] = lexer->lookahead < 0x80 ? (char)lexer->lookahead : '#';
    }
    len++;
    advance(lexer);
  }
  if (valid_symbols[UNLESS] && len == 6 && name[0] == 'u' && name[1] == 'n' && name[2] == 'l' && name[3] == 'e' && name[4] == 's' &&
      name[5] == 's') {
    lexer->mark_end(lexer);
    // `unless(x)` and `unless[0]`, without a space, use a value named `unless`.
    if (lexer->lookahead != ' ' && lexer->lookahead != '\t') {
      return false;
    }
    while (lexer->lookahead == ' ' || lexer->lookahead == '\t') {
      advance(lexer);
    }
    int32_t n = lexer->lookahead;
    bool value = n == '"' || n == ':' || n == '(' || n == '[' || n == '_' || (n >= 'a' && n <= 'z') || (n >= 'A' && n <= 'Z') ||
                 (n >= '0' && n <= '9') || n >= 0x80;
    if (value) {
      lexer->result_symbol = UNLESS;
    }
    return value;
  }
  if (valid_symbols[COMMAND] && len < sizeof name) {
    name[len] = 0;
    if (!word_in(name, KEYWORDS, sizeof KEYWORDS / sizeof KEYWORDS[0])) {
      lexer->mark_end(lexer);
      if (len == 5 && name[0] == 'a' && name[1] == 's' && name[2] == 'y' && name[3] == 'n' && name[4] == 'c' && async_fn_follows(lexer)) {
        return false;
      }
      bool question = lexer->lookahead == '?';
      if (question) {
        // `even?(4)` stays a predicate; `even? 4` is called without parentheses.
        advance(lexer);
        lexer->mark_end(lexer);
        if (lexer->lookahead == '(') {
          lexer->result_symbol = PREDICATE;
          return valid_symbols[PREDICATE];
        }
        if (!command_follows(lexer)) {
          lexer->result_symbol = PREDICATE;
          return valid_symbols[PREDICATE] && word_in(name, PREDICATES, sizeof PREDICATES / sizeof PREDICATES[0]);
        }
        lexer->result_symbol = COMMAND;
        return true;
      }
      if (command_follows(lexer)) {
        lexer->result_symbol = COMMAND;
        return true;
      }
      return false;
    }
  }
  if (!valid_symbols[PREDICATE] || lexer->lookahead != '?') {
    return false;
  }
  advance(lexer);
  lexer->mark_end(lexer);
  if (lexer->lookahead == '(') {
    lexer->result_symbol = PREDICATE;
    return true;
  }
  if (len >= sizeof name) {
    return false;
  }
  name[len] = 0;
  for (unsigned i = 0; i < sizeof PREDICATES / sizeof PREDICATES[0]; i++) {
    const char *p = PREDICATES[i];
    unsigned j = 0;
    while (p[j] && p[j] == name[j]) {
      j++;
    }
    if (!p[j] && !name[j]) {
      lexer->result_symbol = PREDICATE;
      return true;
    }
  }
  return false;
}

/// Consumes `word` if the text continues with it as a whole word.
static bool is_word(TSLexer *lexer, const char *word) {
  for (const char *w = word; *w; w++) {
    if (lexer->lookahead != *w) {
      return false;
    }
    advance(lexer);
  }
  return !is_word_char(lexer->lookahead);
}

/// Does the code at the lexer's position continue the previous line?
/// (The lexer is moved; the token end was marked before.)
static bool starts_continuation(TSLexer *lexer) {
  switch (lexer->lookahead) {
    case '|':  // `|>`, and `|` between the variants of a type
    case '.':  // `.field`, `.method()`, `..`
    case '+':
    case '*':
    case '/':
    case '%':
    case '<':
    case '>':
      return true;
    case '=':
    case '!':
      advance(lexer);
      return lexer->lookahead == '=';
    case 'a':
      return is_word(lexer, "and");
    case 'o':
      return is_word(lexer, "or");
    case 't':
      return is_word(lexer, "then");
    case 'e':
      return is_word(lexer, "else");
    default:
      return false;
  }
}

bool tree_sitter_rythme_external_scanner_scan(void *payload, TSLexer *lexer, const bool *valid_symbols) {
  (void)payload;
  // During error recovery every token is valid: let the other rules decide.
  if (valid_symbols[ERROR_SENTINEL]) {
    return false;
  }

  if (valid_symbols[STRING_CONTENT] && !valid_symbols[NEWLINE]) {
    bool any = false;
    while (lexer->lookahead != '"' && lexer->lookahead != '\\' && lexer->lookahead != '{' && !lexer->eof(lexer)) {
      if (lexer->lookahead == '#') {
        // `#{` starts a value inserted in the text.
        lexer->mark_end(lexer);
        advance(lexer);
        if (lexer->lookahead == '{') {
          lexer->result_symbol = STRING_CONTENT;
          return any;
        }
        any = true;
        continue;
      }
      advance(lexer);
      any = true;
    }
    lexer->mark_end(lexer);
    lexer->result_symbol = STRING_CONTENT;
    return any;
  }

  if (valid_symbols[FOR_DO]) {
    while (is_space(lexer->lookahead)) {
      skip(lexer);
    }
    if (lexer->lookahead == 'd') {
      if (is_word(lexer, "do")) {
        lexer->mark_end(lexer);
        lexer->result_symbol = FOR_DO;
        return true;
      }
      return false;
    }
  }

  if ((valid_symbols[SPACED_MINUS] || valid_symbols[SPACED_DOTS]) && (is_space(lexer->lookahead) || lexer->lookahead == '\n')) {
    // A new line ends a statement where one may end: only spaces before.
    while (is_space(lexer->lookahead) || (lexer->lookahead == '\n' && !valid_symbols[NEWLINE])) {
      skip(lexer);
    }
    if (lexer->lookahead == '-' && valid_symbols[SPACED_MINUS]) {
      advance(lexer);
      int32_t c = lexer->lookahead;
      if (c == '>' || c == '=' || c == '#' || c == '\n' || is_space(c) || lexer->eof(lexer)) {
        return false;
      }
      lexer->mark_end(lexer);
      lexer->result_symbol = SPACED_MINUS;
      return true;
    }
    if (lexer->lookahead == '.' && valid_symbols[SPACED_DOTS]) {
      advance(lexer);
      if (lexer->lookahead != '.') {
        return false;
      }
      advance(lexer);
      int32_t c = lexer->lookahead;
      if (c == '.' || c == '#' || c == '\n' || is_space(c) || lexer->eof(lexer)) {
        return false;
      }
      lexer->mark_end(lexer);
      lexer->result_symbol = SPACED_DOTS;
      return true;
    }
  }

  if (valid_symbols[PREDICATE] || valid_symbols[UNLESS] || valid_symbols[COMMAND]) {
    while (is_space(lexer->lookahead)) {
      skip(lexer);
    }
    if (lexer->lookahead != '\n' && lexer->lookahead != ';') {
      return scan_name(lexer, valid_symbols);
    }
  }

  if (!valid_symbols[NEWLINE]) {
    return false;
  }
  while (is_space(lexer->lookahead)) {
    skip(lexer);
  }
  if (lexer->lookahead == ';') {
    advance(lexer);
    lexer->mark_end(lexer);
    lexer->result_symbol = NEWLINE;
    return true;
  }
  if (lexer->lookahead != '\n') {
    return false;
  }
  advance(lexer);
  lexer->mark_end(lexer);
  // Look at the next line that holds code.
  for (;;) {
    if (is_space(lexer->lookahead) || lexer->lookahead == '\n') {
      advance(lexer);
    } else if (lexer->lookahead == '#') {
      while (lexer->lookahead != '\n' && !lexer->eof(lexer)) {
        advance(lexer);
      }
    } else {
      break;
    }
  }
  if (!lexer->eof(lexer) && starts_continuation(lexer)) {
    return false;
  }
  lexer->result_symbol = NEWLINE;
  return true;
}
