use tree_sitter::Node;

use super::ImportRecord;
use crate::syntax::raw_node_text;

/// Every `#include`, wherever it sits: inside `#if` branches, namespaces or
/// `extern "C"` blocks. A quoted include records its path without the quotes;
/// a system include keeps its angle brackets, because the compiler never looks
/// for `<x.h>` next to the including file and the resolver must know that. An
/// include whose path is a macro names no file, so it records nothing.
pub(super) fn walk_cpp_includes(node: Node<'_>, source: &[u8], imports: &mut Vec<ImportRecord>) {
    if node.kind() == "preproc_include" {
        imports.extend(include_record(node, source));
    }

    let mut cursor = node.walk();

    for child in node.children(&mut cursor) {
        walk_cpp_includes(child, source, imports);
    }
}

fn include_record(node: Node<'_>, source: &[u8]) -> Option<ImportRecord> {
    let path = node.child_by_field_name("path")?;
    let written = match path.kind() {
        "string_literal" => first_named_child(path, "string_content")?,
        "system_lib_string" => path,
        _ => return None,
    };

    Some(ImportRecord {
        specifier: raw_node_text(written, source)?,
        line: node.start_position().row + 1,
        is_type_only: false,
        is_dynamic: false,
        bytes: written.byte_range(),
    })
}

fn first_named_child<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .find(|child| child.kind() == kind)
}
