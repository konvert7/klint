use super::grammar::{
    BooleanOperator, ComplexityGrammar, Construct, is_in_any_field, operator_kind_is, text_of,
};
use super::{assigned_name_node, declared_name_node};
use tree_sitter::Node;

pub(super) struct Cpp;

const FUNCTION_KINDS: &[&str] = &["function_definition", "lambda_expression"];

/// tree-sitter parses every branch of `#if`/`#ifdef` without knowing which
/// one compiles, so code in a branch inside a function body is not scored.
const PREPROCESSOR_BRANCHES: &[&str] = &[
    "preproc_if",
    "preproc_ifdef",
    "preproc_elif",
    "preproc_elifdef",
    "preproc_else",
];

impl ComplexityGrammar for Cpp {
    fn function_kinds(&self) -> &'static [&'static str] {
        FUNCTION_KINDS
    }

    fn construct(&self, node: Node<'_>, parent: Option<Node<'_>>) -> Construct {
        let construct = construct_of_kind(node, parent);
        if construct != Construct::Plain && is_in_preprocessor_branch(node) {
            Construct::Plain
        } else {
            construct
        }
    }

    fn is_boolean_expression(&self, node: Node<'_>) -> bool {
        node.kind() == "binary_expression"
            && operator_kind_is(node, &["&&", "||", "and", "or"])
            && !is_in_preprocessor_branch(node)
    }

    fn is_head(&self, node: Node<'_>, parent: Node<'_>) -> bool {
        is_in_any_field(parent, head_fields(parent.kind()), node)
    }

    fn is_conditional_branch(&self, node: Node<'_>, parent: Node<'_>) -> bool {
        parent.kind() == "conditional_expression"
            && is_in_any_field(parent, &["consequence", "alternative"], node)
    }

    fn boolean_operator(&self, token_kind: &str) -> Option<BooleanOperator> {
        match token_kind {
            "&&" | "and" => Some(BooleanOperator::And),
            "||" | "or" => Some(BooleanOperator::Or),
            _ => None,
        }
    }

    fn declared_name(&self, function: Node<'_>, source: &[u8]) -> Option<String> {
        declared_name_node(function).map(|name| text_of(name, source))
    }

    fn assigned_name(&self, function: Node<'_>, source: &[u8]) -> Option<String> {
        assigned_name_node(function).map(|name| text_of(name, source))
    }
}

fn construct_of_kind(node: Node<'_>, parent: Option<Node<'_>>) -> Construct {
    match node.kind() {
        "if_statement" if is_else_branch(parent) => Construct::ChainedIf,
        "if_statement"
        | "conditional_expression"
        | "switch_statement"
        | "for_statement"
        | "for_range_loop"
        | "while_statement"
        | "do_statement"
        | "catch_clause" => Construct::Nesting,
        "else_clause" if !is_else_if(node) => Construct::Increment,
        "goto_statement" => Construct::Increment,
        _ => Construct::Plain,
    }
}

fn is_else_branch(parent: Option<Node<'_>>) -> bool {
    parent.is_some_and(|p| p.kind() == "else_clause")
}

fn is_else_if(else_clause: Node<'_>) -> bool {
    else_clause
        .named_child(0)
        .is_some_and(|branch| branch.kind() == "if_statement")
}

/// A preprocessor block that wraps a whole function, such as an include
/// guard, does not count: only one between the node and its function does.
fn is_in_preprocessor_branch(node: Node<'_>) -> bool {
    let mut ancestor = node.parent();

    while let Some(current) = ancestor {
        if FUNCTION_KINDS.contains(&current.kind()) {
            return false;
        }

        if PREPROCESSOR_BRANCHES.contains(&current.kind()) {
            return true;
        }

        ancestor = current.parent();
    }

    false
}

fn head_fields(kind: &str) -> &'static [&'static str] {
    match kind {
        "if_statement"
        | "conditional_expression"
        | "switch_statement"
        | "while_statement"
        | "do_statement" => &["condition"],
        "for_statement" => &["initializer", "condition", "update"],
        "for_range_loop" => &["initializer", "type", "declarator", "right"],
        "catch_clause" => &["parameters"],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::complexity::grammar::testing::{all_of_kind, parse};
    use tree_sitter::Tree;

    fn parsed(source: &str) -> Tree {
        parse("a.cpp", source)
    }

    fn fields_of<'a>(parent: Node<'a>, field: &str) -> Vec<Node<'a>> {
        let mut cursor = parent.walk();
        parent.children_by_field_name(field, &mut cursor).collect()
    }

    fn assert_heads_are_the_listed_fields(source: &str, parent_kind: &str, heads: &[&str]) {
        let tree = parsed(source);
        let parent = all_of_kind(tree.root_node(), parent_kind)[0];
        let head_ids: Vec<usize> = heads
            .iter()
            .flat_map(|field| {
                let nodes = fields_of(parent, field);
                assert!(!nodes.is_empty(), "{source}: no `{field}` child");
                nodes
            })
            .map(|node| node.id())
            .collect();

        for index in 0..parent.named_child_count() {
            let child = parent.named_child(index).expect("named child");
            assert_eq!(
                Cpp.is_head(child, parent),
                head_ids.contains(&child.id()),
                "{source}: `{}` child of {parent_kind}",
                child.kind()
            );
        }
    }

    #[test]
    fn else_if_is_chained_and_plain_else_increments() {
        let tree = parsed("void f(bool a, bool b) { if (a) {} else if (b) {} else {} }");
        let ifs = all_of_kind(tree.root_node(), "if_statement");
        let elses = all_of_kind(tree.root_node(), "else_clause");
        assert_eq!(Cpp.construct(ifs[0], ifs[0].parent()), Construct::Nesting);
        assert_eq!(Cpp.construct(ifs[1], ifs[1].parent()), Construct::ChainedIf);
        assert_eq!(Cpp.construct(elses[0], elses[0].parent()), Construct::Plain);
        assert_eq!(
            Cpp.construct(elses[1], elses[1].parent()),
            Construct::Increment
        );
    }

    #[test]
    fn every_nesting_construct_nests() {
        let tree = parsed(
            "void f(bool a, int x) { int t = a ? 1 : 2; switch (x) { default: break; } for (;;) {} for (auto v : xs) {} while (a) {} do {} while (a); try {} catch (...) {} }",
        );

        for kind in [
            "conditional_expression",
            "switch_statement",
            "for_statement",
            "for_range_loop",
            "while_statement",
            "do_statement",
            "catch_clause",
        ] {
            let node = all_of_kind(tree.root_node(), kind)[0];
            assert_eq!(
                Cpp.construct(node, node.parent()),
                Construct::Nesting,
                "{kind}"
            );
        }
    }

    #[test]
    fn goto_increments_and_a_try_adds_nothing() {
        let tree = parsed("void f() { try { goto done; } catch (...) {} done: return; }");
        let goto = all_of_kind(tree.root_node(), "goto_statement")[0];
        let try_statement = all_of_kind(tree.root_node(), "try_statement")[0];
        assert_eq!(Cpp.construct(goto, goto.parent()), Construct::Increment);
        assert_eq!(
            Cpp.construct(try_statement, try_statement.parent()),
            Construct::Plain
        );
    }

    #[test]
    fn a_construct_in_a_preprocessor_branch_of_a_body_is_plain() {
        let tree = parsed("void f(bool a, bool b) {\n#if X\n  if (a && b) {}\n#endif\n}\n");
        let branch_if = all_of_kind(tree.root_node(), "if_statement")[0];
        let branch_and = all_of_kind(tree.root_node(), "binary_expression")[0];
        assert_eq!(
            Cpp.construct(branch_if, branch_if.parent()),
            Construct::Plain
        );
        assert!(!Cpp.is_boolean_expression(branch_and));
    }

    #[test]
    fn a_preprocessor_block_around_the_function_does_not_hide_its_body() {
        let tree =
            parsed("#ifndef H\n#define H\nvoid f(bool a, bool b) { if (a && b) {} }\n#endif\n");
        let guarded_if = all_of_kind(tree.root_node(), "if_statement")[0];
        let guarded_and = all_of_kind(tree.root_node(), "binary_expression")[0];
        assert_eq!(
            Cpp.construct(guarded_if, guarded_if.parent()),
            Construct::Nesting
        );
        assert!(Cpp.is_boolean_expression(guarded_and));
    }

    #[test]
    fn logical_operators_in_both_spellings_are_boolean_and_others_are_not() {
        let tree = parsed(
            "bool f(bool a, bool b) { return (a && b) + (a || b) + (a and b) + (a or b) + (a < b); }",
        );
        let operations = all_of_kind(tree.root_node(), "binary_expression");
        let boolean: Vec<bool> = operations
            .iter()
            .map(|node| Cpp.is_boolean_expression(*node))
            .collect();
        assert_eq!(boolean.iter().filter(|is| **is).count(), 4);
        assert!(!Cpp.is_boolean_expression(*operations.last().expect("comparison")));
    }

    #[test]
    fn and_spellings_are_and_and_or_spellings_are_or() {
        assert_eq!(Cpp.boolean_operator("&&"), Some(BooleanOperator::And));
        assert_eq!(Cpp.boolean_operator("and"), Some(BooleanOperator::And));
        assert_eq!(Cpp.boolean_operator("||"), Some(BooleanOperator::Or));
        assert_eq!(Cpp.boolean_operator("or"), Some(BooleanOperator::Or));
        assert_eq!(Cpp.boolean_operator("+"), None);
    }

    #[test]
    fn listed_fields_of_each_construct_are_heads_and_its_body_is_not() {
        assert_heads_are_the_listed_fields(
            "void f(bool a) { if (a) {} }",
            "if_statement",
            &["condition"],
        );
        assert_heads_are_the_listed_fields(
            "void f(bool a) { int t = a ? 1 : 2; }",
            "conditional_expression",
            &["condition"],
        );
        assert_heads_are_the_listed_fields(
            "void f(int v) { switch (v) { default: break; } }",
            "switch_statement",
            &["condition"],
        );
        assert_heads_are_the_listed_fields(
            "void f() { for (int i = 0; i < 3; i++) {} }",
            "for_statement",
            &["initializer", "condition", "update"],
        );
        assert_heads_are_the_listed_fields(
            "void f() { for (int i = 0; auto v : xs) {} }",
            "for_range_loop",
            &["initializer", "type", "declarator", "right"],
        );
        assert_heads_are_the_listed_fields(
            "void f(bool a) { while (a) {} }",
            "while_statement",
            &["condition"],
        );
        assert_heads_are_the_listed_fields(
            "void f(bool a) { do {} while (a); }",
            "do_statement",
            &["condition"],
        );
        assert_heads_are_the_listed_fields(
            "void f() { try {} catch (const E& e) {} }",
            "catch_clause",
            &["parameters"],
        );
    }

    #[test]
    fn conditional_branches_are_conditional_branches_and_its_test_is_not() {
        let tree = parsed("void f(bool a) { int t = a ? 1 : 2; }");
        let conditional = all_of_kind(tree.root_node(), "conditional_expression")[0];
        let branch = |field: &str| conditional.child_by_field_name(field).expect("field");
        assert!(Cpp.is_conditional_branch(branch("consequence"), conditional));
        assert!(Cpp.is_conditional_branch(branch("alternative"), conditional));
        assert!(!Cpp.is_conditional_branch(branch("condition"), conditional));
    }

    #[test]
    fn functions_take_their_declarator_or_assigned_name() {
        let source = "int Foo::bar() { return 0; }\nauto g = [](int x) { return x; };";
        let tree = parsed(source);
        let definition = all_of_kind(tree.root_node(), "function_definition")[0];
        let lambda = all_of_kind(tree.root_node(), "lambda_expression")[0];
        assert_eq!(
            Cpp.declared_name(definition, source.as_bytes()),
            Some("Foo::bar".to_string())
        );
        assert_eq!(Cpp.declared_name(lambda, source.as_bytes()), None);
        assert_eq!(
            Cpp.assigned_name(lambda, source.as_bytes()),
            Some("g".to_string())
        );
    }
}
