["metatype" "property" "extends" "version"] @keyword
(block type: (identifier) @type)
(metatype_definition name: (string) @type.definition)
(property_definition name: (string) @property)
(block name: (string) @title)
(property_key) @property
(type_expression name: (identifier) @type.builtin)
(path_reference (identifier) @variable)
(string) @string
(escape_sequence) @string.escape
(number) @number
(boolean) @boolean
(null) @constant.builtin
(comment) @comment
["{" "}" "[" "]" "(" ")"] @punctuation.bracket
["=" "," "." ";"] @punctuation.delimiter
