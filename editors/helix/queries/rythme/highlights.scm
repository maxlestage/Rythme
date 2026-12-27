; Colors for Rythme in Helix (a copy of editors/tree-sitter-rythme/queries/highlights.scm
; with the capture names of Helix's themes).
; The patterns never capture the same node twice, so that their order does
; not matter (editors disagree on which of two captures wins).

; Keywords

"fn" @keyword.function

[
  "if"
  "then"
  "else"
  "match"
  "unless"
] @keyword.control.conditional

[
  "for"
  "while"
  "in"
  "break"
  "continue"
] @keyword.control.repeat

[
  "do"
  "end"
  "return"
  "test"
  "where"
] @keyword

"type" @keyword.storage.type

[
  "use"
  "as"
] @keyword.control.import

; `use shapes/circle as c`, `c.Circle(r)` in a pattern
[
  (module_name)
  (path_segment)
] @namespace

[
  "and"
  "or"
  "not"
] @keyword.operator

; `requires`, `ensures`, `invariant`
(promise_keyword) @keyword

; Definitions and calls

(function_definition
  name: (identifier) @function)

(definition
  pattern: (identifier) @function
  value: (lambda))

(call
  function: (identifier) @function)

(pipe_expression
  right: (identifier) @function)

; `print "hi"`: a call without parentheses
(command_call
  function: (identifier) @function)

(method_call
  method: (field_name) @function.method)

(parameters
  (identifier) @variable.parameter)

; `fn adult?(p)`, `even?(4)`, and the parameters of a block: `do |x| ... end`
(function_definition
  name: (predicate) @function)

(call
  function: (predicate) @function)

(block_parameters
  (identifier) @variable.parameter)

; `fn area(w: Int)`, `do |n: Int|`, `fn greet(name greeting = "Hello")`
(typed_parameter
  pattern: (identifier) @variable.parameter)

(default_parameter
  name: (identifier) @variable.parameter)

(typed_block_parameter
  pattern: (identifier) @variable.parameter)

; Types and constructors

(type_identifier) @type

(constructor) @constructor

; Types written in the code: `w: Int`, `-> List(a)`
[
  (type_name)
  (type_variable)
] @type

; Fields

(field_expression
  field: (field_name) @variable.other.member)

(record_field
  key: (field_name) @variable.other.member)

(shorthand_field
  (field_name) @variable.other.member)

(field_pattern
  key: (field_name) @variable.other.member)

; Literals

(integer) @constant.numeric.integer

(float) @constant.numeric.float

(symbol) @string.special.symbol

(boolean) @constant.builtin.boolean

(string
  "\"" @string)

(string_content) @string

(escape_sequence) @constant.character.escape

(interpolation
  [
    "{"
    "#{"
    "}"
  ] @punctuation.special)

((comment) @comment.line
  (#not-match? @comment.line "^##"))

((comment) @comment.line.documentation
  (#match? @comment.line.documentation "^##"))

; Operators and punctuation

[
  "+"
  "-"
  "*"
  "/"
  "//"
  "%"
  "**"
  "=="
  "!="
  "<"
  "<="
  ">"
  ">="
  "|>"
  ".."
  "->"
  "="
  "+="
  "-="
  "*="
  "/="
  "?"
  "|"
] @operator

[
  "("
  ")"
  "["
  "]"
] @punctuation.bracket

(record
  [
    "{"
    "}"
  ] @punctuation.bracket)

(record_pattern
  [
    "{"
    "}"
  ] @punctuation.bracket)

(brace_block
  [
    "{"
    "}"
  ] @punctuation.bracket)

(block_parameters
  [
    "|"
    "||"
  ] @punctuation.special)

[
  ","
  ":"
  "."
] @punctuation.delimiter
