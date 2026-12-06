//! MFL (Metaforge modelling language) support for the [tree-sitter] parsing library.
//!
//! ```
//! let code = r#"entity "Customer" { attribute "id" { type = uuid } }"#;
//! let mut parser = tree_sitter::Parser::new();
//! parser
//!     .set_language(&tree_sitter_mfl::LANGUAGE.into())
//!     .expect("Error loading MFL grammar");
//! let tree = parser.parse(code, None).unwrap();
//! assert!(!tree.root_node().has_error());
//! ```
//!
//! [tree-sitter]: https://tree-sitter.github.io/

use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_mfl() -> *const ();
}

/// The tree-sitter [`LanguageFn`] for MFL.
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_mfl) };

/// The content of the grammar's `node-types.json`.
pub const NODE_TYPES: &str = include_str!("../../src/node-types.json");

/// Syntax-highlighting query.
pub const HIGHLIGHTS_QUERY: &str = include_str!("../../queries/highlights.scm");

#[cfg(test)]
mod tests {
    fn parse(code: &str) -> tree_sitter::Tree {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&super::LANGUAGE.into()).expect("load MFL grammar");
        parser.parse(code, None).expect("parse")
    }

    #[test]
    fn can_load_grammar() {
        parse("");
    }

    #[test]
    fn reserved_words_are_keys_but_not_prefixes() {
        let tree = parse(r#"plugin "p" { version = "0.1.0" null_count = 3 extends_note = "x" v = null }"#);
        assert!(!tree.root_node().has_error(), "{}", tree.root_node().to_sexp());
        let sexp = tree.root_node().to_sexp();
        assert!(sexp.contains("(null)"), "{sexp}");
    }

    #[test]
    fn every_repository_model_parses() {
        // Metaforge's model corpus, vendored at the repository root (see tests/fixtures/README.md).
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/models");
        let mut stack = vec![root];
        let mut count = 0;
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "mfl") {
                    let source = std::fs::read_to_string(&path).unwrap();
                    let tree = parse(&source);
                    assert!(!tree.root_node().has_error(), "{} does not parse", path.display());
                    count += 1;
                }
            }
        }
        assert!(count >= 5, "found only {count} .mfl files");
    }
}
