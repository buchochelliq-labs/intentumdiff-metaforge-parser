/**
 * tree-sitter grammar for MFL, the Metaforge modelling language.
 *
 * Mirrors Metaforge's pest grammar (packages/core/src/parser/grammar.pest in
 * Metaforge), which stays the reference parser: every model it accepts must
 * parse here without an ERROR node. Metaforge's test suite checks that against
 * this grammar. It exists for tools that speak tree-sitter: this repository's
 * IntentumDiff parser component (semantic diffs for Git review and Verlato
 * release notes) and editor highlighting.
 *
 * Shape:
 *   version = "1.0"
 *   metatype "data_product" extends "entity" { property "sla" { type = string } }
 *   entity "Customer" { tier = logical  attribute "id" { type = uuid } }
 */

const RESERVED = ["metatype", "property", "version", "extends", "true", "false", "null"];

module.exports = grammar({
  name: "mfl",

  extras: ($) => [/\s/, $.comment],

  // Keyword extraction: `null_count` lexes as one identifier, never `null` + `_count`.
  word: ($) => $.identifier,

  rules: {
    source_file: ($) => repeat($._statement),

    _statement: ($) => choice($.version_statement, $.metatype_definition, $.block),

    version_statement: ($) => seq("version", "=", field("value", $.string)),

    metatype_definition: ($) =>
      seq(
        "metatype",
        field("name", $.string),
        optional(seq("extends", field("parent", $.string))),
        "{",
        repeat(choice($.property_definition, $.assignment)),
        "}",
      ),

    property_definition: ($) =>
      seq("property", field("name", $.string), "{", repeat($.assignment), "}"),

    // The block type is any identifier: stdlib types (entity, domain, ...) and
    // metatypes a model declares. Which ones exist is checked by the Rust core.
    block: ($) =>
      seq(
        field("type", $.identifier),
        field("name", $.string),
        "{",
        repeat(choice($.block, $.assignment)),
        "}",
      ),

    assignment: ($) =>
      seq(field("key", $.property_key), "=", field("value", $._value), optional(";")),

    // Keys may be any word, reserved words included (`version = "0.1.0"`).
    property_key: ($) => choice($.identifier, ...RESERVED),

    _value: ($) =>
      choice($.array, $.path_reference, $.type_expression, $.string, $.number, $.boolean, $.null),

    // entity.Customer   attribute.Order.customer_id  (at least one dot)
    path_reference: ($) => seq($.identifier, repeat1(seq(".", $.identifier))),

    // uuid   string(255)   decimal(10, 2)   map(string, string)
    type_expression: ($) => seq(field("name", $.identifier), optional($.type_arguments)),

    type_arguments: ($) =>
      seq("(", commaSep1(choice($.number, $.type_expression)), ")"),

    array: ($) => seq("[", optional(commaSep1($._value)), "]"),

    string: ($) =>
      seq(
        '"',
        repeat(choice(alias(token.immediate(prec(1, /[^"\\]+/)), $.string_content), $.escape_sequence)),
        token.immediate('"'),
      ),

    escape_sequence: (_) => token.immediate(/\\(["\\nrt]|u[0-9a-fA-F]{4})/),

    number: (_) => /-?[0-9]+(_[0-9]+)*(\.[0-9]+(_[0-9]+)*)?/,

    boolean: (_) => choice("true", "false"),

    null: (_) => "null",

    identifier: (_) => /[A-Za-z][A-Za-z0-9_]*/,

    comment: (_) =>
      token(choice(seq("//", /[^\n]*/), seq("/*", /[^*]*\*+([^/*][^*]*\*+)*/, "/"))),
  },
});

function commaSep1(rule) {
  return seq(rule, repeat(seq(",", rule)));
}
