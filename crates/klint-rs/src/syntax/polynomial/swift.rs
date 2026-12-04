use super::shape::{
    Collection, LoopShape, PolynomialGrammar, chain_key, child_of_kind, compact, field,
    first_named_child, named_children, names_in, split_counter, text,
};
use tree_sitter::Node;

pub(super) struct Swift;

const ITERATION_METHODS: &[&str] = &[
    "forEach",
    "map",
    "compactMap",
    "flatMap",
    "filter",
    "reduce",
    "contains",
    "first",
    "firstIndex",
    "allSatisfy",
];
const WRAPPING_MEMBERS: &[&str] = &[
    "count",
    "indices",
    "keys",
    "values",
    "lazy",
    "enumerated",
    "reversed",
    "sorted",
    "filter",
    "map",
];
const COUNTING_MEMBERS: &[&str] = &["indices"];
const SCOPE_KINDS: &[&str] = &[
    "function_declaration",
    "init_declaration",
    "deinit_declaration",
    "lambda_literal",
];

impl PolynomialGrammar for Swift {
    fn loop_shape<'a>(
        &self,
        node: Node<'a>,
        source: &[u8],
        _accumulator: Option<&str>,
    ) -> Option<LoopShape<'a>> {
        match node.kind() {
            "for_statement" => Some(for_loop(node, source)),
            "while_statement" | "repeat_while_statement" => Some(
                LoopShape::new(node, Collection::Unknown)
                    .inner(named_children(node).into_iter().map(Some)),
            ),
            "call_expression" => method_call(node, source),
            "assignment" => self_copy(node, source),
            _ => None,
        }
    }

    fn starts_scope(&self, node: Node<'_>) -> bool {
        SCOPE_KINDS.contains(&node.kind())
    }

    fn pushed_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String> {
        let (receiver, method) = member_call(node, source)?;
        matches!(method, "append" | "insert").then(|| compact(receiver, source))
    }

    fn drained_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String> {
        let (receiver, method) = member_call(node, source)?;
        matches!(
            method,
            "popLast" | "popFirst" | "removeLast" | "removeFirst" | "removeAll"
        )
        .then(|| compact(receiver, source))
    }
}

fn for_loop<'a>(node: Node<'a>, source: &[u8]) -> LoopShape<'a> {
    let items = field(node, "collection");
    let names = names_in(field(node, "item"), &["simple_identifier"], source);
    let counts = items.is_some_and(|items| {
        items.kind() == "range_expression"
            || member_name(items, source).is_some_and(|m| COUNTING_MEMBERS.contains(&m))
    });
    let (counters, elements) = match items.and_then(|items| member_name(items, source)) {
        _ if counts => (names, Vec::new()),
        Some("enumerated") => split_counter(names),
        _ => (Vec::new(), names),
    };
    let collection = items.map_or(Collection::Unknown, |items| collection(items, source));

    LoopShape::new(node, collection)
        .outer([items])
        .inner([child_of_kind(node, &["statements"]), field(node, "where")])
        .counters(counters)
        .elements(elements)
}

/// The member a navigation names, also through a call: `xs.indices`, `xs.enumerated()`.
fn member_name<'s>(node: Node<'_>, source: &'s [u8]) -> Option<&'s str> {
    navigation(node, source).map(|(_, name)| name)
}

fn navigation<'a, 's>(node: Node<'a>, source: &'s [u8]) -> Option<(Node<'a>, &'s str)> {
    let navigation = match node.kind() {
        "call_expression" => first_named_child(node)?,
        _ => node,
    };
    if navigation.kind() != "navigation_expression" {
        return None;
    }

    let suffix = field(navigation, "suffix").and_then(|suffix| field(suffix, "suffix"))?;
    Some((field(navigation, "target")?, text(suffix, source)))
}

fn collection(node: Node<'_>, source: &[u8]) -> Collection {
    match node.kind() {
        "simple_identifier" | "self_expression" => chain_key(node, source),
        "navigation_expression" | "call_expression" => match navigation(node, source) {
            Some((target, member)) if WRAPPING_MEMBERS.contains(&member) => {
                collection(target, source)
            }
            _ => chain_key(node, source),
        },
        "range_expression" => {
            field(node, "end").map_or(Collection::Unknown, |end| collection(end, source))
        }
        "additive_expression" => {
            field(node, "lhs").map_or(Collection::Unknown, |l| collection(l, source))
        }
        // tree-sitter-swift parses `!xs.contains(x)` as `(!xs).contains(x)`.
        "prefix_expression" => {
            field(node, "target").map_or(Collection::Unknown, |t| collection(t, source))
        }
        "tuple_expression" => {
            first_named_child(node).map_or(Collection::Unknown, |v| collection(v, source))
        }
        "integer_literal" | "array_literal" | "line_string_literal" => Collection::Constant,
        _ => Collection::Unknown,
    }
}

fn member_call<'a, 's>(node: Node<'a>, source: &'s [u8]) -> Option<(Node<'a>, &'s str)> {
    (node.kind() == "call_expression").then(|| navigation(node, source))?
}

fn method_call<'a>(node: Node<'a>, source: &[u8]) -> Option<LoopShape<'a>> {
    let (target, method) = member_call(node, source)?;
    if !ITERATION_METHODS.contains(&method) {
        return None;
    }

    let suffix = child_of_kind(node, &["call_suffix"]);
    let lambda = suffix.and_then(|suffix| closure_argument(suffix));
    let arguments = suffix
        .and_then(|suffix| child_of_kind(suffix, &["value_arguments"]))
        .map(named_children)
        .unwrap_or_default();
    let shape = LoopShape::new(node, collection(target, source))
        .outer([first_named_child(node)])
        .outer(
            arguments
                .into_iter()
                .filter(|a| !contains(*a, lambda))
                .map(Some),
        );

    Some(match lambda {
        Some(lambda) => shape
            .inner([child_of_kind(lambda, &["statements"])])
            .elements(lambda_parameters(lambda, source)),
        None => shape,
    })
}

fn contains(outer: Node<'_>, inner: Option<Node<'_>>) -> bool {
    inner.is_some_and(|inner| outer.byte_range().contains(&inner.start_byte()))
}

fn closure_argument(suffix: Node<'_>) -> Option<Node<'_>> {
    child_of_kind(suffix, &["lambda_literal"]).or_else(|| {
        let arguments = child_of_kind(suffix, &["value_arguments"])?;
        named_children(arguments)
            .into_iter()
            .filter_map(|argument| field(argument, "value"))
            .find(|value| value.kind() == "lambda_literal")
    })
}

fn lambda_parameters(lambda: Node<'_>, source: &[u8]) -> Vec<String> {
    let declared = field(lambda, "type")
        .map(|kind| names_in(Some(kind), &["simple_identifier"], source))
        .unwrap_or_default();

    if declared.is_empty() {
        vec!["$0".to_string()]
    } else {
        declared
    }
}

/// `acc = acc + [x]` copies the whole accumulator on every pass.
fn self_copy<'a>(node: Node<'a>, source: &[u8]) -> Option<LoopShape<'a>> {
    let target = compact(field(node, "target")?, source);
    let value = field(node, "result")?;
    let copies = value.kind() == "additive_expression"
        && field(value, "lhs").is_some_and(|lhs| compact(lhs, source) == target)
        && field(value, "rhs").is_some_and(|rhs| rhs.kind() == "array_literal");

    copies.then(|| LoopShape::new(node, Collection::Copy))
}
