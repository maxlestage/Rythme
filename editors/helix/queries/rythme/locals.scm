; Scopes and definitions of Rythme in Helix: the uses of a parameter get
; the color of the parameter.

[
  (source_file)
  (function_definition)
  (block)
  (lambda)
  (do_block)
  (brace_block)
  (match_arm)
  (for_expression)
  (test_definition)
] @local.scope

(parameters
  (identifier) @local.definition.variable.parameter)

(default_parameter
  name: (identifier) @local.definition.variable.parameter)

(block_parameters
  (identifier) @local.definition.variable.parameter)

(for_patterns
  (identifier) @local.definition.variable)

(identifier) @local.reference
