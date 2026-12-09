//! MFL parser plugin for IntentumDiff: full-parse mode.
//!
//! Parses `.mfl` model files with the tree-sitter-mfl grammar inside Rust/Wasm and
//! emits an IntentumDiff `SemanticTree`, so a model change reviews as model changes
//! ("attribute amount: type changed", "relationship order_customer added",
//! "attribute email moved from Contact to Person") instead of line edits. Verlato
//! drafts release notes for model repositories from the same trees.
//!
//! Review model:
//!   * every `block` (`entity "Customer" { … }`, `attribute "id" { … }`) is
//!     class-like and labelled with its qualified name (`Customer.id`); nested
//!     blocks carry their enclosing block as `parent_type`;
//!   * assignments and values carry the block they sit in as `parent_type`, so
//!     a value edit is attributable to its column without walking the tree;
//!   * `metatype` / `property` definitions are labelled the same way;
//!   * an `assignment` is labelled with its key and keeps its value as a child,
//!     so `type = decimal(10, 2)` → `decimal(12, 2)` is a value edit on `type`.

use std::collections::HashMap;

use intentumdiff_plugin_sdk::{
    cst::CstNode,
    tree::SemanticNode,
    ts_convert::{convert_semantic_classed, literal_label, node_to_cst},
};

wit_bindgen::generate!({
    path: "wit/plugin.wit",
    world: "parser-plugin",
});

use crate::exports::intentdiff::plugin::parser::{
    ExamplePair, Guest, LanguageInfoRecord, ParserMode,
};

const PLUGIN_METADATA: &str = include_str!("../plugin_metadata.info");

const GRAMMAR_ID: &str = "mfl";

const TRIVIA: &[&str] = &["comment"];

const SEMANTIC_TYPES: &[&str] = &[
    "source_file",
    "version_statement",
    "metatype_definition",
    "property_definition",
    "block",
    "assignment",
    "array",
    "path_reference",
    "type_expression",
    "string",
    "number",
    "boolean",
    "null",
];

fn is_semantic(node_type: &str) -> bool {
    SEMANTIC_TYPES.contains(&node_type)
}

fn is_class_like(node_type: &str) -> bool {
    matches!(node_type, "block" | "metatype_definition")
}

fn is_method_like(node_type: &str) -> bool {
    // A nested block (attribute in entity, index in table, …) belongs to its
    // enclosing block; the SDK only sets parent_type when one encloses it.
    matches!(node_type, "block" | "property_definition")
}

/// The unquoted value of a `string` node: its `string_content` and escapes.
fn string_value(node: &CstNode) -> String {
    if node.children.is_empty() {
        return node.text_or_empty().trim_matches('"').to_string();
    }
    node.children.iter().map(|c| c.text_or_empty()).collect()
}

fn first_child<'a>(node: &'a CstNode, kind: &str) -> Option<&'a CstNode> {
    node.children.iter().find(|c| c.node_type == kind)
}

/// `decimal(10, 2)`, `map(string, string)`, `uuid`.
fn type_expression_text(node: &CstNode) -> String {
    let name = first_child(node, "identifier").map(|n| n.text_or_empty().to_string()).unwrap_or_default();
    match first_child(node, "type_arguments") {
        Some(args) => {
            let parts: Vec<String> = args
                .children
                .iter()
                .map(|a| match a.node_type.as_str() {
                    "type_expression" => type_expression_text(a),
                    _ => a.text_or_empty().to_string(),
                })
                .collect();
            format!("{}({})", name, parts.join(", "))
        }
        None => name,
    }
}

fn label_for(node: &CstNode) -> String {
    match node.node_type.as_str() {
        // The block's own name; `qualify_blocks` prefixes the enclosing blocks.
        "block" => first_child(node, "string").map(string_value).unwrap_or_default(),
        "metatype_definition" => {
            let mut strings = node.children.iter().filter(|c| c.node_type == "string");
            let name = strings.next().map(string_value).unwrap_or_default();
            match strings.next() {
                Some(parent) => format!("metatype {name} extends {}", string_value(parent)),
                None => format!("metatype {name}"),
            }
        }
        "property_definition" => {
            let name = first_child(node, "string").map(string_value).unwrap_or_default();
            format!("property {name}")
        }
        "assignment" => first_child(node, "property_key")
            .map(|k| match k.children.first() {
                // `type = …`: the key wraps an identifier; reserved-word keys
                // (`version = …`) are anonymous tokens, so the key is a leaf.
                Some(ident) => ident.text_or_empty().to_string(),
                None => k.text_or_empty().to_string(),
            })
            .filter(|k| !k.is_empty())
            .unwrap_or_else(|| "assignment".to_string()),
        "version_statement" => "version".to_string(),
        "path_reference" => node
            .children
            .iter()
            .map(|c| c.text_or_empty())
            .collect::<Vec<_>>()
            .join("."),
        "type_expression" => type_expression_text(node),
        "string" => string_value(node),
        "array" => format!("[{}]", node.children.len()),
        "source_file" => "model".to_string(),
        _ => {
            if node.is_leaf() {
                return node.text_or_empty().to_string();
            }
            literal_label(node).unwrap_or_else(|| node.node_type.clone())
        }
    }
}

fn parse_source(source: &str) -> Result<CstNode, String> {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_mfl::LANGUAGE.into())
        .map_err(|_| "Failed to load MFL grammar".to_string())?;
    let tree = parser.parse(source, None).ok_or_else(|| "Parse failed".to_string())?;
    let mut root = node_to_cst(tree.root_node(), source.as_bytes());
    strip_trivia(&mut root);
    Ok(root)
}

/// Drop comments before hashing: structural hashes cover the whole CST subtree,
/// so a comment edit would otherwise change the hash of its enclosing block.
fn strip_trivia(node: &mut CstNode) {
    node.children.retain(|c| !TRIVIA.contains(&c.node_type.as_str()));
    for child in &mut node.children {
        strip_trivia(child);
    }
}

fn error_json(message: &str) -> String {
    serde_json::json!({ "error": message }).to_string()
}

pub fn semantic_tree(source: &str) -> Result<SemanticNode, String> {
    let root = parse_source(source)?;
    let mut memo: HashMap<usize, String> = HashMap::new();
    convert_semantic_classed(
        &root,
        "0",
        None,
        &mut memo,
        &|t| TRIVIA.contains(&t),
        &is_semantic,
        &is_class_like,
        &is_method_like,
        &label_for,
    )
    .map(|mut tree| {
        qualify_blocks(&mut tree, None);
        tree
    })
    .ok_or_else(|| "Empty semantic tree".to_string())
}

/// Label every block with its qualified name: `users`, `users.display_name`,
/// `kernel.users.users_tenant_idx`. A qualified name is what tools that read
/// the review as symbols expect (Verlato keeps only identifier-shaped labels
/// as added / removed / renamed symbols), and it says where a column lives
/// without the reader opening the file. Nested blocks name the block that
/// holds them as `parent_type`. Labels are not hashed, so this changes no
/// structural hash.
fn qualify_blocks(node: &mut SemanticNode, parent: Option<&str>) {
    let mut scope = parent.map(str::to_string);
    if node.node_type == "block" {
        let name = match parent {
            Some(p) if !node.label.is_empty() => format!("{p}.{}", node.label),
            _ => node.label.clone(),
        };
        node.parent_type = parent.map(str::to_string);
        node.label = name.clone();
        scope = Some(name);
        // The name is the label now. As a child of its own it would turn a
        // rename into an edit of a string inside an unchanged column; without
        // it, renaming `display_name` changes the column itself. The block's
        // structural hash, taken from the CST, still covers the name.
        if let Some(i) = node.children.iter().position(|c| c.node_type == "string") {
            node.children.remove(i);
        }
    } else if node.parent_type.is_none() {
        // Assignments and values name the block they sit in, so a review can
        // say *which* column's `type` changed, not just that a `type` did.
        node.parent_type = parent.map(str::to_string);
    }
    for child in &mut node.children {
        qualify_blocks(child, scope.as_deref());
    }
}

pub fn process_impl(source: &str) -> String {
    match semantic_tree(source) {
        Ok(tree) => serde_json::to_string(&tree)
            .unwrap_or_else(|e| error_json(&format!("Serialisation error: {e}"))),
        Err(e) => error_json(&e),
    }
}

pub fn detect_language_impl(filename: &str) -> String {
    if filename.to_lowercase().ends_with(".mfl") {
        GRAMMAR_ID.to_string()
    } else {
        String::new()
    }
}

fn language_info_for(ids: Vec<String>) -> Vec<LanguageInfoRecord> {
    let metadata = intentumdiff_plugin_sdk::metadata::parse_plugin_metadata(PLUGIN_METADATA);
    ids.into_iter()
        .map(|language_id| {
            let info = metadata.language_or_default(&language_id);
            LanguageInfoRecord {
                language_id: info.language_id,
                language_name: info.language_name,
                language_short_name: info.language_short_name,
                monaco_language: info.monaco_language,
                default_filename: info.default_filename,
                language_file_extensions: info.language_file_extensions,
                author: metadata.author().to_string(),
                plugin_version: metadata.plugin_version().to_string(),
                last_updated: metadata.last_updated().to_string(),
            }
        })
        .collect()
}

struct MflParser;

impl Guest for MflParser {
    fn get_parser_mode() -> ParserMode {
        ParserMode::FullParse
    }
    fn grammar_id() -> String {
        GRAMMAR_ID.to_string()
    }
    fn detect_language(filename: String, _content: String) -> String {
        detect_language_impl(&filename)
    }
    fn preprocess_source(source: String) -> String {
        source
    }
    fn process(input: String, _language: String, _filename: String) -> String {
        process_impl(&input)
    }
    fn trivia_node_types() -> Vec<String> {
        TRIVIA.iter().map(|s| s.to_string()).collect()
    }
    fn language_ids() -> Vec<String> {
        vec![GRAMMAR_ID.to_string()]
    }
    fn language_info() -> Vec<LanguageInfoRecord> {
        language_info_for(Self::language_ids())
    }
    fn priority() -> i32 {
        0
    }
    fn example(_language: String) -> ExamplePair {
        ExamplePair {
            old: "entity \"Order\" {\n  tier = physical\n  attribute \"id\" { type = uuid primary_key = true }\n  attribute \"amount\" { type = decimal(10, 2) }\n}\n".to_string(),
            new: "entity \"Order\" {\n  tier = physical\n  attribute \"id\" { type = uuid primary_key = true }\n  attribute \"amount\" { type = decimal(12, 2) nullable = false }\n  attribute \"currency\" { type = string(3) }\n}\n".to_string(),
        }
    }
}

// The component exports exist only in the Wasm build: their `ns:pkg/iface#fn` symbol
// names are not valid in a native cdylib version script, and native builds (tests,
// in-process use) call the functions directly.
#[cfg(target_arch = "wasm32")]
export!(MflParser);

#[cfg(test)]
mod tests {
    use super::*;

    fn compliance_process(source: &str) -> String {
        MflParser::process(source.to_string(), "mfl".to_string(), String::new())
    }

    fn compliance_detect(filename: &str, content: &str) -> String {
        MflParser::detect_language(filename.to_string(), content.to_string())
    }

    intentumdiff_plugin_sdk::plugin_compliance_tests! {
        process: compliance_process,
        detect_fn: compliance_detect,
        detect_cases: [
            ("model.mfl", "", "mfl"),
            ("example.mfl", "", "mfl"),
            ("notes.unrecognised-extension", "", ""),
        ],
        grammar_id: "mfl",
        language_ids: ["mfl"],
        samples: [
            &MflParser::example("mfl".to_string()).old,
            &MflParser::example("mfl".to_string()).new,
        ],
        exported_grammar_id: MflParser::grammar_id,
        exported_language_ids: MflParser::language_ids,
    }
    use intentumdiff_plugin_sdk::testing as t;

    fn find<'a>(node: &'a serde_json::Value, label: &str) -> Option<&'a serde_json::Value> {
        if node["label"] == label {
            return Some(node);
        }
        node["children"].as_array()?.iter().find_map(|c| find(c, label))
    }

    #[test]
    fn identity() {
        assert_eq!(MflParser::grammar_id(), "mfl");
        assert!(MflParser::language_ids().contains(&MflParser::grammar_id()));
        assert!(matches!(MflParser::get_parser_mode(), ParserMode::FullParse));
        let info = MflParser::language_info();
        assert_eq!(info.len(), 1);
        assert_eq!(info[0].language_short_name, "MFL");
    }

    #[test]
    fn detects_mfl_files_only() {
        assert_eq!(detect_language_impl("models/sales.mfl"), "mfl");
        assert_eq!(detect_language_impl("MODEL.MFL"), "mfl");
        assert_eq!(detect_language_impl("main.tf"), "");
    }

    #[test]
    fn empty_and_whitespace_are_valid_json() {
        t::assert_valid_json(&process_impl(""), "process(empty)");
        t::assert_valid_json(&process_impl(" \n\t "), "process(whitespace)");
    }

    #[test]
    fn example_parses_without_error() {
        let ex = MflParser::example("mfl".into());
        for src in [ex.old, ex.new] {
            let out = process_impl(&src);
            t::assert_no_error(&out, "process(example)");
            t::assert_root_node_type(&out, "source_file", "process(example)");
        }
    }

    #[test]
    fn labels_carry_model_meaning() {
        let out = process_impl(
            "metatype \"plugin\" extends \"entity\" { property \"version\" { type = string } }\n\
             entity \"Order\" {\n  attribute \"amount\" { type = decimal(10, 2) ref = entity.Customer }\n}\n",
        );
        let tree: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert!(find(&tree, "metatype plugin extends entity").is_some(), "{out}");
        assert!(find(&tree, "Order").is_some(), "{out}");
        assert!(find(&tree, "property version").is_some(), "{out}");
        assert!(find(&tree, "decimal(10, 2)").is_some(), "{out}");
        assert!(find(&tree, "entity.Customer").is_some(), "{out}");
        let attr = find(&tree, "Order.amount").expect("qualified attribute label");
        assert_eq!(attr["parent_type"], "Order", "{attr}");
        let key = find(attr, "type").expect("assignment labelled by key");
        assert_eq!(key["parent_type"], "Order.amount", "{key}");
    }

    #[test]
    fn comments_are_trivia() {
        let a = semantic_tree("entity \"E\" { x = 1 }").unwrap();
        let b = semantic_tree("// note\nentity \"E\" { /* c */ x = 1 }").unwrap();
        let block_hash = |n: &SemanticNode| serde_json::to_value(n).unwrap()["children"][0]["structural_hash"].clone();
        assert_eq!(block_hash(&a), block_hash(&b));
    }

    #[test]
    fn every_fixture_model_parses() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let mut stack = vec![root];
        let mut count = 0;
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "mfl") {
                    let out = process_impl(&std::fs::read_to_string(&path).unwrap());
                    t::assert_no_error(&out, &path.display().to_string());
                    count += 1;
                }
            }
        }
        assert!(count >= 5);
    }
}
