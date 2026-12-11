use super::grammar::{
    Grammar, Role, Target, block_target, body_target, ends_with_braced_body, field_nodes,
    is_braceless_exit, named_children, node_text,
};
use super::keyword::Keyword;
use tree_sitter::Node;

pub(super) struct Cpp;

const CONTAINERS: &[&str] = &["compound_statement", "case_statement"];

impl Grammar for Cpp {
    fn containers(&self) -> &'static [&'static str] {
        CONTAINERS
    }

    fn is_body_member(&self, child: Node<'_>, field: Option<&str>) -> bool {
        child.is_named() && field != Some("value")
    }

    fn classify<'a>(&self, member: Node<'a>) -> Role<'a> {
        if member.kind() == "comment" {
            return Role::Comment;
        }

        Role::Statement(target_of(unwrap_wrappers(member)))
    }

    fn assigned_names(&self, statement: Node<'_>, source: &[u8]) -> Vec<String> {
        let node = unwrap_wrappers(statement);
        match node.kind() {
            "declaration" => field_nodes(node, "declarator")
                .into_iter()
                .flat_map(|declarator| declarator_names(declarator, source))
                .collect(),
            "expression_statement" => named_children(node)
                .into_iter()
                .next()
                .map_or_else(Vec::new, |expression| {
                    assigned_identifier(expression, source)
                }),
            _ => Vec::new(),
        }
    }

    fn is_condition_name(&self, node: Node<'_>) -> bool {
        node.kind() == "identifier"
    }

    fn is_directive_line(&self, line: &str) -> bool {
        line.trim_start().starts_with('#')
    }

    fn is_exiting_guard(&self, member: Node<'_>) -> bool {
        is_braceless_exit(unwrap_wrappers(member), EXITS, Some("else_clause"))
    }
}

const EXITS: &[&str] = &[
    "return_statement",
    "throw_statement",
    "continue_statement",
    "break_statement",
];

/// The statement a label or a `[[likely]]`-style attribute is attached to.
fn unwrap_wrappers(node: Node<'_>) -> Node<'_> {
    match node.kind() {
        "labeled_statement" | "attributed_statement" => named_children(node)
            .into_iter()
            .last()
            .map_or(node, unwrap_wrappers),
        _ => node,
    }
}

fn target_of(node: Node<'_>) -> Option<Target<'_>> {
    let target = match node.kind() {
        "if_statement" => Target {
            keyword: Keyword::If,
            written: "if",
            ends_with_block: ends_with_braced_body(node, "compound_statement", Some("else_clause")),
            conditions: field_nodes(node, "condition"),
        },
        "for_statement" | "for_range_loop" => {
            body_target(node, Keyword::For, "for", "compound_statement")
        }
        "while_statement" => body_target(node, Keyword::While, "while", "compound_statement"),
        "do_statement" => Target {
            keyword: Keyword::While,
            written: "do",
            ends_with_block: false,
            conditions: Vec::new(),
        },
        "switch_statement" => Target {
            keyword: Keyword::Switch,
            written: "switch",
            ends_with_block: true,
            conditions: field_nodes(node, "condition"),
        },
        "try_statement" => block_target(Keyword::Try, "try"),
        "return_statement" => Target {
            keyword: Keyword::Return,
            written: "return",
            ends_with_block: false,
            conditions: Vec::new(),
        },
        _ => return None,
    };
    Some(target)
}

/// The names a declarator introduces. `*p`, `&r` and `p = 1` wrap the name in
/// further declarators; `auto [a, b]` introduces several.
fn declarator_names(declarator: Node<'_>, source: &[u8]) -> Vec<String> {
    match declarator.kind() {
        "identifier" => vec![node_text(declarator, source)],
        "structured_binding_declarator" => named_children(declarator)
            .into_iter()
            .filter(|child| child.kind() == "identifier")
            .map(|identifier| node_text(identifier, source))
            .collect(),
        _ => declarator
            .child_by_field_name("declarator")
            .or_else(|| named_children(declarator).into_iter().next())
            .map_or_else(Vec::new, |inner| declarator_names(inner, source)),
    }
}

fn assigned_identifier(expression: Node<'_>, source: &[u8]) -> Vec<String> {
    match expression.kind() {
        "assignment_expression" => expression
            .child_by_field_name("left")
            .filter(|left| left.kind() == "identifier")
            .map(|left| vec![node_text(left, source)])
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}
