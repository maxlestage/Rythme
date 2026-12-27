/**
 * @file Tree-sitter grammar for Rythme, a simple, purely functional language.
 * @license Proprietary, see ../../LICENSE
 *
 * It follows src/lexer.rs and src/parser.rs. New lines end statements,
 * except inside `()`, `[]`, `{}` and texts, after an operator, or when the
 * next line starts with an operator that continues the expression (`|>`,
 * `.`, `+`, `and`, `else`...): the external scanner (src/scanner.c) only
 * emits a new line where the grammar accepts one, and decides about the
 * continuations by looking at the next line.
 *
 * The scanner also reads the names that end with `?` (`even?`): a name
 * directly followed by `?` is one name when `(` follows directly
 * (`even?(4)`, `fn adult?(p)`) or when it is a name of Rythme 1 removed in
 * 2.0 (`xs.empty?`), which Rythme still reads as one name to explain it;
 * otherwise the `?` is the operator (`value?`). (Rythme also knows the
 * functions defined with `?` in the file; this grammar does not.)
 *
 * And it reads the name of a call without parentheses (`print "hi"`,
 * `print x, y`): a name that starts a statement or a result (a branch of
 * `if`, a case of `match`, the body after the `=` of a function), followed
 * on its line by a space and the start of a value. Rythme reads `x -1` and `xs [0]` as a
 * subtraction and an index when the code gives `x` and `xs` values; this
 * grammar always reads them as calls (`rythme fmt` writes the others
 * `x - 1` and `xs[0]`).
 *
 * And it reads a `-` or a `..` that has a space before it and touches what
 * follows (`[1 -2]`, `[a ..b]`): in a sequence (a list, the arguments of a
 * call, a record...), it starts a new element, as a space before `[` or `(`
 * does (`[[1] [2]]`, `[f (x)]`). Elsewhere a `-` is still a
 * subtraction (`y = x -1`, which `rythme fmt` writes `x - 1`).
 *
 * Types may be written in the code, for the checker: after a parameter, a
 * name given a value or a field of a variant (`w: Int`, `total: Float =
 * 0.0`, `Circle(radius: Float)`), and after the parameters of a function
 * for its result (`fn area(r) -> Float = ...`). A type may take type
 * variables: `type Tree(a) = Leaf | Node(left: Tree(a), value: a, right: Tree(a))`.
 *
 * `break` and `continue` are not keywords of Rythme: the scanner reads them
 * as such where a statement or a result starts, with nothing after them. (A
 * program may use them as names; this grammar does not look for that.)
 *
 * `requires`, `ensures` and `invariant` are not keywords either: the scanner
 * reads them as such where a statement starts, with a condition after them on
 * their line (`requires n > 0`).
 */

/// <reference types="tree-sitter-cli/dsl" />
// @ts-check

const PREC = {
  lambda: 1,
  or: 2,
  and: 3,
  not: 4,
  compare: 5,
  pipe: 6,
  range: 7,
  add: 8,
  multiply: 9,
  unary: 10,
  power: 11,
  postfix: 12,
};

/** Words that may name a field after `.` or in a record. */
const KEYWORDS = ['fn', 'if', 'then', 'else', 'match', 'for', 'while', 'return', 'end', 'do', 'type', 'test', 'use', 'and', 'or', 'not', 'true', 'false'];

/**
 * `rule, rule, ...` with an optional trailing comma; the commas may be left
 * out, as in REBOL: `rule rule ...`.
 * @param {RuleOrLiteral} rule
 */
function commaSep(rule, loose = rule) {
  return optional(seq(rule, repeat(choice(seq(',', rule), prec.dynamic(-1, loose))), optional(',')));
}

/**
 * Items separated by new lines, with blank lines anywhere.
 * @param {GrammarSymbols<string>} $
 * @param {RuleOrLiteral} rule
 */
/** A `(` after a name: touching it or not (`token.immediate` is the `(` of a call). */
function paren() {
  return choice('(', token.immediate('('));
}

function lines($, rule) {
  return seq(repeat($._newline), optional(seq(rule, repeat(seq(repeat1($._newline), rule)), repeat($._newline))));
}

module.exports = grammar({
  name: 'rythme',

  externals: $ => [
    $._newline,
    $.string_content,
    $._error_sentinel,
    $.predicate,
    $._unless,
    $._command_name,
    $._for_do,
    $._spaced_minus,
    $._spaced_dots,
    $._loop_do_line,
    $._break,
    $._continue,
    $._promise,
  ],

  extras: $ => [/[ \t\r\n\f﻿]/, ';', $.comment],

  word: $ => $.identifier,

  conflicts: $ => [
    [$._loose_pattern, $.constructor_pattern],
    [$._pattern, $.default_parameter],
    [$._expression, $.assignment],
    [$._expression, $._loose_expression],
    [$._type, $.generic_type],
    [$.parenthesized_expression, $.arguments],
    [$.do_block, $.do_expression],
    [$.unit, $.arguments],
    [$.rest_pattern],
    [$._pattern, $._number_pattern],
    [$._pattern, $.constructor_pattern],
    [$._expression, $._pattern, $.constructor_pattern],
    [$._expression, $._pattern, $._number_pattern],
    [$.spread, $.rest_pattern],
    [$._expression, $._pattern],
    [$.list, $.list_pattern],
    [$.record, $.record_pattern],
    [$.shorthand_field, $.field_pattern],
    [$.unit, $.unit_pattern],
    [$._expression, $.constructor_pattern],
    [$._expression, $.negative_number],
    [$._expression, $._number_pattern],
    [$._expression, $.prefix_pattern],
    [$._expression, $.rest_pattern],
    [$._expression, $.qualified_constructor],
    [$.if_expression, $.branch],
  ],

  supertypes: $ => [$._expression, $._pattern],

  inline: $ => [$._branch_result],

  rules: {
    source_file: $ => lines($, $._item),

    _item: $ => choice($.use_declaration, $.type_definition, $.test_definition, $._statement),

    _statement: $ => choice($.function_definition, $.definition, $.assignment, $.command_call, $._jump, $.promise, $._expression),

    /** `requires n > 0`, `ensures result >= 0`, `invariant total >= 0`. */
    promise: $ => seq(field('kind', alias($._promise, $.promise_keyword)), field('condition', $._expression)),

    /** `print x, y`: a call without parentheses, then a `do` block given to it. */
    command_call: $ =>
      prec.right(
        seq(
          field('function', alias($._command_name, $.identifier)),
          field('arguments', $.command_arguments),
          optional(field('block', $.do_block)),
        ),
      ),

    command_arguments: $ => prec.right(seq($._expression, repeat(choice(seq(',', $._expression), prec.dynamic(-1, $._loose_expression))))),

    /** What leaves the nearest loop, or goes on with its next turn. */
    _jump: $ => choice($.break_expression, $.continue_expression),

    break_expression: $ => alias($._break, 'break'),

    continue_expression: $ => alias($._continue, 'continue'),

    comment: _ => token(seq('#', /[^\n]*/)),

    // ----- top-level items ------------------------------------------------

    /** `use geometry`, `use shapes/circle as circle`, `use "geometry.ry" as geo`, `use "geometry.ry"`. */
    use_declaration: $ =>
      seq('use', field('path', choice($.string, $.module_path)), optional(seq('as', field('alias', alias($.identifier, $.module_name))))),

    /** `geometry`, `shapes/circle`, `../common/tools`: a file without `.ry`. */
    module_path: $ => seq(repeat(seq(choice(alias($.identifier, $.path_segment), '..'), '/')), alias($.identifier, $.module_name)),

    type_definition: $ =>
      seq(
        'type',
        field('name', alias($.constructor, $.type_identifier)),
        optional(field('parameters', $.type_parameters)),
        '=',
        optional('|'),
        $.variant,
        repeat(seq('|', $.variant)),
        optional($.type_condition),
      ),

    /** `where value >= 0`: what is true of every value of the type. */
    type_condition: $ => seq('where', field('condition', $._expression)),

    /** `(a, b)` in `type Pair(a, b) = ...`: the type variables of the type. */
    type_parameters: $ =>
      seq(paren(), alias($.identifier, $.type_variable), repeat(seq(optional(','), alias($.identifier, $.type_variable))), optional(','), ')'),

    variant: $ => seq(field('name', $.constructor), optional($.variant_fields)),

    variant_fields: $ => seq(paren(), commaSep(choice($.identifier, $.typed_field)), ')'),

    /** `radius: Float`: a field and its written type. */
    typed_field: $ => seq(field('name', $.identifier), field('type', $.type_annotation)),

    test_definition: $ => seq('test', field('name', $.string), $._body),

    // ----- definitions ----------------------------------------------------

    function_definition: $ =>
      seq(
        // `async fn fetch(url) = ...`: a call starts it and gives a Task.
        // A name, not a keyword: `async` stays a name everywhere else.
        optional(field('async', alias($.identifier, $.async_marker))),
        'fn',
        field('name', choice($.identifier, $.predicate)),
        field('parameters', $.parameters),
        optional(field('return_type', $.return_type)),
        optional(field('guard', $.guard)),
        $._body,
      ),

    parameters: $ =>
      seq(
        paren(),
        commaSep(choice($._pattern, $.typed_parameter, $.default_parameter), choice($._loose_pattern, $.typed_parameter, $.default_parameter)),
        ')',
      ),

    /** `w: Int`: a parameter and its written type. */
    typed_parameter: $ => seq(field('pattern', $._pattern), field('type', $.type_annotation)),

    /** `n = 2`, `n: Int = 2`: a parameter that a call may leave out, and its value then. */
    default_parameter: $ =>
      seq(field('name', $.identifier), optional(field('type', $.type_annotation)), '=', field('value', $._expression)),

    /** `-> Int`: the written type of the result of a function. */
    return_type: $ => seq('->', field('type', $._type)),

    guard: $ => seq('if', $._expression),

    _body: $ => choice(seq('=', field('body', $._result)), seq($._newline, field('body', $.block))),

    /**
     * A result: a branch of `if`, a case of `match`, the body after the `=`
     * of a function or a test. A call without parentheses may be written
     * there, as at the start of a statement: `if ok then print "yes" else
     * print "no"`.
     */
    _result: $ => choice($.command_call, $._jump, $._expression),

    /**
     * A branch written after `then`, `else` or `->`: it may also give a value
     * to a name (`if x > max then max = x`, `Some(n) -> total += n`).
     */
    _branch_result: $ => choice($.definition, $.assignment, $._result),

    block: $ => seq(lines($, $._statement), 'end'),

    definition: $ =>
      seq(field('pattern', $._pattern), optional(field('type', $.type_annotation)), '=', field('value', $._expression)),

    /**
     * `total += x`: the name gets a new value, computed from the one it has;
     * `p.x = 3`, `xs[0] += 1`: a part of the value of a name.
     */
    assignment: $ =>
      choice(
        seq(field('name', $.identifier), field('operator', choice('+=', '-=', '*=', '/=')), field('value', $._expression)),
        prec.dynamic(
          1,
          seq(
            field('part', choice($.field_expression, $.index_expression)),
            field('operator', choice('=', '+=', '-=', '*=', '/=')),
            field('value', $._expression),
          ),
        ),
      ),

    // ----- written types ----------------------------------------------------

    /** `: Int`, after a name. */
    type_annotation: $ => seq(':', $._type),

    /** `Int`, `Shape`, `List(Int)`... and `a`, a type variable: any type, the same one everywhere in a definition. */
    _type: $ =>
      choice(
        alias($.constructor, $.type_name),
        $.generic_type,
        $.qualified_type,
        alias($.identifier, $.type_variable),
        $.list_type,
        $.record_type,
        $.function_type,
      ),

    /** `List(Int)`, `Dict(Text, Int)`. */
    generic_type: $ => seq(field('name', alias($.constructor, $.type_name)), paren(), commaSep($._type), ')'),

    /** `geo.Shape`: a type of the file used as `geo`. */
    qualified_type: $ =>
      seq(field('module', alias($.identifier, $.module_name)), '.', field('name', alias($.constructor, $.type_name))),

    /** `[Int]`. */
    list_type: $ => seq('[', $._type, ']'),

    /** `{name: Text, age: Int}`. */
    record_type: $ => seq('{', commaSep($.field_type), '}'),

    field_type: $ => seq(field('key', $._field_key), ':', field('type', $._type)),

    /** `fn(Int, Int) -> Bool`. */
    function_type: $ => seq('fn', paren(), commaSep($._type), ')', '->', field('result', $._type)),

    // ----- expressions ----------------------------------------------------

    _expression: $ =>
      choice(
        $.identifier,
        $.predicate,
        $.constructor,
        $.integer,
        $.float,
        $.string,
        $.symbol,
        $.boolean,
        $.unit,
        $.list,
        $.record,
        $.parenthesized_expression,
        $.call,
        $.index_expression,
        $.field_expression,
        $.method_call,
        $.try_expression,
        $.unary_expression,
        $.await_expression,
        $.not_expression,
        $.binary_expression,
        $.pipe_expression,
        $.range_expression,
        $.if_expression,
        $.unless_expression,
        $.match_expression,
        $.for_expression,
        $.while_expression,
        $.return_expression,
        $.do_expression,
        $.lambda,
      ),

    /**
     * An element written without a comma before it: `-x` only after a space
     * (`[a -1]`); `[a - 1]` and `[a-1]` are one element.
     */
    _loose_expression: $ =>
      choice(
        alias($._spaced_negation, $.unary_expression),
        $.identifier,
        $.predicate,
        $.constructor,
        $.integer,
        $.float,
        $.string,
        $.symbol,
        $.boolean,
        $.list,
        $.record,
        $.unit,
        $.parenthesized_expression,
        $.call,
        $.index_expression,
        $.field_expression,
        $.method_call,
        $.try_expression,
        $.await_expression,
        $.not_expression,
        $.binary_expression,
        $.pipe_expression,
        $.range_expression,
        $.if_expression,
        $.unless_expression,
        $.match_expression,
        $.for_expression,
        $.while_expression,
        $.return_expression,
        $.do_expression,
        $.lambda,
      ),

    parenthesized_expression: $ => seq('(', $._expression, ')'),

    unit: _ => seq('(', ')'),

    list: $ => seq('[', commaSep(choice($._expression, $.spread), choice($._loose_expression, $.spread)), ']'),

    spread: $ => seq(choice('..', alias($._spaced_dots, '..')), $._expression),

    record: $ => seq('{', commaSep(choice($.record_field, $.shorthand_field, $.spread)), '}'),

    record_field: $ => seq(field('key', $._field_key), ':', field('value', $._expression)),

    shorthand_field: $ => field('key', alias($.identifier, $.field_name)),

    _field_key: $ => choice($._field_name, $.string),

    /** A field name: a name, a constructor-like name, or a keyword. */
    _field_name: $ =>
      choice(
        alias($.identifier, $.field_name),
        alias($.predicate, $.field_name),
        alias($.constructor, $.field_name),
        ...KEYWORDS.map(k => alias(k, $.field_name)),
      ),

    // Right associative: a block after `f(x)` belongs to that call.
    call: $ =>
      prec.right(
        PREC.postfix,
        seq(
          field('function', $._expression),
          choice(seq(field('arguments', $.arguments), optional(field('block', $._block))), field('block', $._block)),
        ),
      ),

    /** A block given as the last argument: `do |x| ... end` or `{ |x| ... }`. */
    _block: $ => choice($.do_block, $.brace_block),

    do_block: $ => seq('do', optional(field('parameters', $.block_parameters)), field('body', $.block)),

    /**
     * `{ |x| ... }`: its `{` and the first `|` are read as one token, so that
     * a record that follows an element without a comma (`f(a) {name: "Ada"}`)
     * is never taken for a block.
     */
    brace_block: $ =>
      seq(
        alias(token(seq('{', /[ \t]*/, '|')), '{'),
        field('parameters', alias($._brace_parameters, $.block_parameters)),
        lines($, $._statement),
        '}',
      ),

    _brace_parameters: $ => choice('|', seq(commaSep(choice($._block_parameter, $.typed_block_parameter)), '|')),

    block_parameters: $ => choice('||', seq('|', commaSep(choice($._block_parameter, $.typed_block_parameter)), '|')),

    _block_parameter: $ =>
      choice($.identifier, $.constructor_pattern, $.list_pattern, $.record_pattern, $.parenthesized_pattern, $.unit_pattern),

    /** `|n: Int|`. */
    typed_block_parameter: $ => seq(field('pattern', $._block_parameter), field('type', $.type_annotation)),

    /** `f(x)`: the `(` touches the function (`f (x)` is two elements, without commas). */
    arguments: $ => seq(token.immediate('('), commaSep($._expression, $._loose_expression), ')'),

    index_expression: $ =>
      prec(PREC.postfix, seq(field('value', $._expression), token.immediate('['), field('index', $._expression), ']')),

    field_expression: $ => prec(PREC.postfix, seq(field('value', $._expression), '.', field('field', $._field_name))),

    /** `value.name(arguments)` calls `name(value, arguments)`; a block may follow. */
    method_call: $ =>
      prec.right(
        PREC.postfix + 1,
        seq(
          field('value', $._expression),
          '.',
          field('method', $._field_name),
          choice(seq(field('arguments', $.arguments), optional(field('block', $._block))), field('block', $._block)),
        ),
      ),

    try_expression: $ => prec(PREC.postfix, seq($._expression, '?')),

    unary_expression: $ => prec(PREC.unary, seq(field('operator', '-'), field('operand', $._expression))),

    /** `-1` after a space, in a sequence: a new element (`[a -1]`). */
    _spaced_negation: $ => prec(PREC.unary, seq(field('operator', alias($._spaced_minus, '-')), field('operand', $._expression))),

    not_expression: $ => prec(PREC.not, seq(field('operator', 'not'), field('operand', $._expression))),

    /** `await task`: the result of a task (the call of an `async fn`). */
    await_expression: $ => prec(PREC.unary, seq(field('operator', 'await'), field('operand', $._expression))),

    binary_expression: $ => {
      /** @type {[number, RuleOrLiteral, 'left' | 'right'][]} */
      const table = [
        [PREC.or, 'or', 'left'],
        [PREC.and, 'and', 'left'],
        [PREC.compare, choice('==', '!=', '<', '<=', '>', '>='), 'left'],
        [PREC.add, choice('+', '-'), 'left'],
        [PREC.multiply, choice('*', '/', '//', '%'), 'left'],
        [PREC.power, '**', 'right'],
      ];
      return choice(
        ...table.map(([p, op, assoc]) =>
          prec[assoc](p, seq(field('left', $._expression), field('operator', op), field('right', $._expression))),
        ),
        // `y = x -1` subtracts outside a sequence; in one, `-1` is a new element.
        prec.dynamic(
          -10,
          prec.left(PREC.add, seq(field('left', $._expression), field('operator', alias($._spaced_minus, '-')), field('right', $._expression))),
        ),
      );
    },

    pipe_expression: $ => prec.left(PREC.pipe, seq(field('left', $._expression), '|>', field('right', $._expression))),

    range_expression: $ => prec.left(PREC.range, seq(field('start', $._expression), '..', field('end', $._expression))),

    /**
     * On one line, or with one expression in each branch, `else` is optional
     * (`if ready then go()`). On several lines, the branches hold statements
     * and one `end` closes the whole chain.
     */
    if_expression: $ =>
      choice(
        prec.right(
          PREC.lambda,
          seq(
            'if',
            field('condition', $._expression),
            'then',
            field('consequence', $._branch_result),
            optional(seq('else', field('alternative', $._branch_result))),
          ),
        ),
        // One expression below `then` or `else`, without `end`.
        seq(
          'if',
          field('condition', $._expression),
          'then',
          choice(
            seq($._newline, field('consequence', $._result), 'else', optional($._newline), field('alternative', $._result)),
            seq(field('consequence', $._result), 'else', $._newline, field('alternative', $._result)),
          ),
        ),
        prec.dynamic(
          1,
          seq(
            'if',
            field('condition', $._expression),
            'then',
            field('consequence', $.branch),
            repeat(seq('else', 'if', field('condition', $._expression), 'then', field('consequence', $.branch))),
            optional(seq('else', field('alternative', $.branch))),
            'end',
          ),
        ),
      ),

    /** The lines of a branch, on the lines after `then` or `else`. */
    branch: $ => seq(repeat1($._newline), $._statement, repeat(seq(repeat1($._newline), $._statement)), repeat($._newline)),

    /** `unless c then a else b`: the same as `if c then b else a`. */
    unless_expression: $ =>
      prec.right(
        PREC.lambda,
        seq(
          alias($._unless, 'unless'),
          field('condition', $._expression),
          'then',
          field('consequence', $._result),
          'else',
          field('alternative', $._result),
        ),
      ),

    match_expression: $ =>
      seq('match', field('subject', $._expression), $._newline, lines($, $.match_arm), 'end'),

    match_arm: $ =>
      seq(field('pattern', $._pattern), optional(field('guard', $.guard)), '->', field('body', $._branch_result)),

    do_expression: $ => seq('do', field('body', $.block)),

    /**
     * `for x in xs do ... end`: the names (patterns) of each element, what it goes
     * through, the body. Its `do` is read by the scanner where the loop waits for it,
     * so that it is never taken for a block given to a call (`for x in f(y) do`).
     */
    for_expression: $ =>
      seq(
        'for',
        field('pattern', alias($._for_patterns, $.for_patterns)),
        'in',
        field('value', $._expression),
        $._loop_body,
      ),

    /** `while condition do ... end`: its `do` is read like the one of a `for`. */
    while_expression: $ => seq('while', field('condition', $._expression), $._loop_body),

    /**
     * The body of a loop: lines up to `end`, or one statement on the line of
     * `do`, without `end` (`for x in xs do print(x)`). The scanner tells them
     * apart, as src/parser.rs does (`Parser::on_one_line`).
     */
    _loop_body: $ =>
      choice(
        seq(alias($._for_do, 'do'), field('body', $.block)),
        seq(alias($._loop_do_line, 'do'), field('body', choice($.definition, $.assignment, $.command_call, $._jump, $._expression))),
      ),

    /** `return value`: leaves the function with this value (`return` alone: `()`). */
    return_expression: $ => prec.right(PREC.lambda, seq('return', optional($._result))),

    _for_patterns: $ => repeat1(choice($._block_parameter, $.typed_block_parameter)),

    lambda: $ =>
      prec.right(
        PREC.lambda,
        seq('fn', field('parameters', $.parameters), optional(field('return_type', $.return_type)), $._body),
      ),

    // ----- patterns -------------------------------------------------------

    _pattern: $ =>
      choice(
        $.identifier,
        $.constructor,
        $.constructor_pattern,
        $.qualified_constructor,
        $.integer,
        $.float,
        $.negative_number,
        $.string,
        $.symbol,
        $.boolean,
        $.unit_pattern,
        $.parenthesized_pattern,
        $.list_pattern,
        $.record_pattern,
        $.or_pattern,
        $.range_pattern,
        $.prefix_pattern,
      ),

    /** A pattern written without a comma before it: not `-1`, or a symbol that touches the name before. */
    _loose_pattern: $ =>
      choice(
        alias($._spaced_negative_number, $.negative_number),
        $.identifier,
        $.constructor,
        $.constructor_pattern,
        $.qualified_constructor,
        $.integer,
        $.float,
        $.string,
        $.boolean,
        $.unit_pattern,
        $.parenthesized_pattern,
        $.list_pattern,
        $.record_pattern,
        $.or_pattern,
        $.range_pattern,
        $.prefix_pattern,
      ),

    constructor_pattern: $ =>
      seq(field('constructor', choice($.constructor, $.qualified_constructor)), paren(), commaSep($._pattern, $._loose_pattern), ')'),

    /** `geo.Circle`: a constructor of the file used as `geo`. */
    qualified_constructor: $ =>
      seq(field('module', alias($.identifier, $.module_name)), '.', field('constructor', $.constructor)),

    negative_number: $ => seq('-', choice($.integer, $.float)),

    /** `-1` after a space, in a sequence of patterns: a new element (`[a -1]`). */
    _spaced_negative_number: $ => seq(alias($._spaced_minus, '-'), choice($.integer, $.float)),

    unit_pattern: _ => seq('(', ')'),

    parenthesized_pattern: $ => seq('(', $._pattern, ')'),

    list_pattern: $ =>
      seq(
        '[',
        commaSep(choice($._pattern, $.rest_pattern), choice($._pattern, alias($._spaced_negative_number, $.negative_number), $.rest_pattern)),
        ']',
      ),

    rest_pattern: $ => seq(choice('..', alias($._spaced_dots, '..')), optional($.identifier)),

    record_pattern: $ => seq('{', commaSep(choice($.field_pattern, $.rest_pattern)), '}'),

    field_pattern: $ =>
      choice(
        seq(field('key', $._field_key), ':', field('pattern', $._pattern)),
        field('key', alias($.identifier, $.field_name)),
      ),

    or_pattern: $ => prec.left(seq($._pattern, '|', $._pattern)),

    /** `1..9`, `-0.5..0.5`: a number from the first to the second. */
    range_pattern: $ => seq(field('start', $._number_pattern), '..', field('end', $._number_pattern)),

    _number_pattern: $ => choice($.integer, $.float, $.negative_number),

    /** `"Mr " + name`: a text that starts with this text, and the rest. */
    prefix_pattern: $ => seq(field('prefix', $.string), '+', field('rest', $.identifier)),

    // ----- tokens ---------------------------------------------------------

    string: $ => seq('"', repeat(choice($.string_content, $.escape_sequence, $.interpolation)), token.immediate('"')),

    escape_sequence: _ => token.immediate(/\\(u\{[0-9a-fA-F]+\}|#\{?|[ntr0\\"{}])/),

    /** `{x}`, or `#{x}` as in Ruby. */
    interpolation: $ => seq(choice(token.immediate('{'), token.immediate(prec(1, '#{'))), $._expression, '}'),

    /** `:ok`, `:even?`: a name used as a value. */
    symbol: _ => /:[\p{L}_][\p{L}\p{M}\p{N}_]*\??/,

    integer: _ => token(choice(/0x[0-9a-fA-F_]+/, /0b[01_]+/, /[0-9][0-9_]*/)),

    float: _ => token(choice(/[0-9][0-9_]*\.[0-9][0-9_]*([eE][+-]?[0-9]+)?/, /[0-9][0-9_]*[eE][+-]?[0-9]+/)),

    boolean: _ => choice('true', 'false'),

    identifier: _ => /[\p{Ll}\p{Lm}\p{Lo}_][\p{L}\p{M}\p{N}_]*/,

    constructor: _ => /[\p{Lu}\p{Lt}][\p{L}\p{M}\p{N}_]*/,
  },
});
