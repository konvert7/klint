use super::shape::{
    Collection, LoopShape, PolynomialGrammar, chain_key, compact, field, first_named_child,
    named_children, names_in, split_counter, text,
};
use tree_sitter::Node;

pub(super) struct Rust;

const ITERATION_METHODS: &[&str] = &[
    "for_each",
    "map",
    "filter",
    "filter_map",
    "flat_map",
    "any",
    "all",
    "find",
    "find_map",
    "position",
    "fold",
    "contains",
];
const WRAPPING_METHODS: &[&str] = &[
    "iter",
    "iter_mut",
    "into_iter",
    "enumerate",
    "keys",
    "values",
    "rev",
    "cloned",
    "copied",
    "len",
    "chars",
    "bytes",
    "skip",
    "take",
    "windows",
    "chunks",
    "filter",
    "map",
];
const SCOPE_KINDS: &[&str] = &["function_item", "closure_expression"];

impl PolynomialGrammar for Rust {
    fn loop_shape<'a>(
        &self,
        node: Node<'a>,
        source: &[u8],
        _accumulator: Option<&str>,
    ) -> Option<LoopShape<'a>> {
        match node.kind() {
            "for_expression" => Some(for_loop(node, source)),
            "while_expression" | "loop_expression" => Some(
                LoopShape::new(node, Collection::Unknown)
                    .inner([field(node, "condition"), field(node, "body")]),
            ),
            "call_expression" => method_call(node, source),
            "assignment_expression" => self_copy(node, source),
            _ => None,
        }
    }

    fn starts_scope(&self, node: Node<'_>) -> bool {
        SCOPE_KINDS.contains(&node.kind())
    }

    fn pushed_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String> {
        let (receiver, method) = method_parts(node, source)?;
        matches!(method, "push" | "push_back").then(|| compact(receiver, source))
    }

    fn drained_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String> {
        let (receiver, method) = method_parts(node, source)?;
        matches!(
            method,
            "pop" | "pop_front" | "pop_back" | "clear" | "truncate" | "drain"
        )
        .then(|| compact(receiver, source))
    }
}

fn for_loop<'a>(node: Node<'a>, source: &[u8]) -> LoopShape<'a> {
    let value = field(node, "value");
    let names = names_in(field(node, "pattern"), &["identifier"], source);
    let (counters, elements) = match value.map(|v| (v.kind(), last_method(v, source))) {
        Some(("range_expression", _)) => (names, Vec::new()),
        Some((_, Some("enumerate"))) => split_counter(names),
        _ => (Vec::new(), names),
    };
    let collection = value.map_or(Collection::Unknown, |value| collection(value, source));

    LoopShape::new(node, collection)
        .outer([value])
        .inner([field(node, "body")])
        .counters(counters)
        .elements(elements)
}

fn last_method<'s>(node: Node<'_>, source: &'s [u8]) -> Option<&'s str> {
    method_parts(node, source).map(|(_, method)| method)
}

fn collection(node: Node<'_>, source: &[u8]) -> Collection {
    match node.kind() {
        "reference_expression" => {
            field(node, "value").map_or(Collection::Unknown, |v| collection(v, source))
        }
        "index_expression" if is_window(node) => Collection::Unknown,
        "parenthesized_expression" | "index_expression" => {
            first_named_child(node).map_or(Collection::Unknown, |inner| collection(inner, source))
        }
        "identifier" | "self" | "field_expression" => chain_key(node, source),
        "range_expression" => range_end(node, source),
        "binary_expression" => {
            field(node, "left").map_or(Collection::Unknown, |l| collection(l, source))
        }
        "call_expression" => match method_parts(node, source) {
            Some((receiver, method)) if WRAPPING_METHODS.contains(&method) => {
                collection(receiver, source)
            }
            _ => Collection::Unknown,
        },
        "integer_literal" | "array_expression" | "string_literal" | "macro_invocation" => {
            Collection::Constant
        }
        _ => Collection::Unknown,
    }
}

/// `xs[a..b]` is a window of `xs`, not the whole collection.
fn is_window(index: Node<'_>) -> bool {
    index
        .named_child(1)
        .is_some_and(|range| range.kind() == "range_expression" && range.named_child_count() == 2)
}

fn range_end(range: Node<'_>, source: &[u8]) -> Collection {
    match named_children(range).as_slice() {
        [_, end] => collection(*end, source),
        _ => Collection::Unknown,
    }
}

fn method_parts<'a, 's>(node: Node<'a>, source: &'s [u8]) -> Option<(Node<'a>, &'s str)> {
    let function = field(node, "function").filter(|_| node.kind() == "call_expression")?;
    if function.kind() != "field_expression" {
        return None;
    }

    Some((
        field(function, "value")?,
        text(field(function, "field")?, source),
    ))
}

fn method_call<'a>(node: Node<'a>, source: &[u8]) -> Option<LoopShape<'a>> {
    let (receiver, method) = method_parts(node, source)?;
    if !ITERATION_METHODS.contains(&method) {
        return None;
    }

    let arguments = field(node, "arguments")
        .map(named_children)
        .unwrap_or_default();
    let closure = arguments
        .iter()
        .copied()
        .find(|a| a.kind() == "closure_expression");
    let others = arguments
        .iter()
        .copied()
        .filter(|a| Some(*a) != closure)
        .map(Some);
    let shape = LoopShape::new(node, collection(receiver, source))
        .headed_at(field(field(node, "function")?, "field")?)
        .outer([field(node, "function")])
        .outer(others);

    Some(match closure {
        Some(closure) => shape.inner([field(closure, "body")]).elements(names_in(
            field(closure, "parameters"),
            &["identifier"],
            source,
        )),
        None => shape,
    })
}

/// `acc = [acc, x].concat()` copies the whole accumulator on every pass.
fn self_copy<'a>(node: Node<'a>, source: &[u8]) -> Option<LoopShape<'a>> {
    let target = compact(field(node, "left")?, source);
    let (receiver, method) = method_parts(field(node, "right")?, source)?;
    let copies = method == "concat"
        && named_children(receiver)
            .iter()
            .any(|item| compact(*item, source) == target);

    copies.then(|| LoopShape::new(node, Collection::Copy))
}
