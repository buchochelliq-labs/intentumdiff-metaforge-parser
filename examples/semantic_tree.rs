//! Print the SemanticTree the plugin emits for an .mfl file:
//! `cargo run --example semantic_tree -- model.mfl`
fn main() {
    let path = std::env::args().nth(1).expect("usage: semantic_tree <file.mfl>");
    let source = std::fs::read_to_string(&path).expect("read file");
    println!("{}", intentumdiff_metaforge_parser::process_impl(&source));
}
