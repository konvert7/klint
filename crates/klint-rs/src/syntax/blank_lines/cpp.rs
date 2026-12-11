use super::grammar::{Grammar, Role};
use tree_sitter::Node;

pub(super) struct Cpp;

impl Grammar for Cpp {
    fn containers(&self) -> &'static [&'static str] {
        &[]
    }

    fn is_body_member(&self, _child: Node<'_>, _field: Option<&str>) -> bool {
        false
    }

    fn classify<'a>(&self, _member: Node<'a>) -> Role<'a> {
        Role::Statement(None)
    }

    fn assigned_names(&self, _statement: Node<'_>, _source: &[u8]) -> Vec<String> {
        Vec::new()
    }

    fn is_condition_name(&self, _node: Node<'_>) -> bool {
        false
    }
}
