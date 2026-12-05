use super::shape::{
    Collection, LoopShape, PolynomialGrammar, chain_key, compact, field, first_named_child,
    named_children, names_in, run_length, text,
};
use tree_sitter::Node;

pub(super) struct JavaScript;

const ITERATION_METHODS: &[&str] = &[
    "forEach",
    "map",
    "filter",
    "reduce",
    "reduceRight",
    "some",
    "every",
    "find",
    "findIndex",
    "findLast",
    "findLastIndex",
    "flatMap",
    "includes",
    "indexOf",
    "lastIndexOf",
];
const ACCUMULATING_METHODS: &[&str] = &["reduce", "reduceRight"];
const WRAPPING_METHODS: &[&str] = &[
    "slice",
    "filter",
    "map",
    "keys",
    "values",
    "entries",
    "toSorted",
    "toReversed",
];
const WRAPPING_FUNCTIONS: &[&str] = &[
    "Object.keys",
    "Object.values",
    "Object.entries",
    "Array.from",
];
const SCOPE_KINDS: &[&str] = &[
    "function_declaration",
    "function_expression",
    "function",
    "arrow_function",
    "method_definition",
    "generator_function_declaration",
    "generator_function",
];
const CALLBACK_KINDS: &[&str] = &["arrow_function", "function_expression", "function"];
const BINDING_KINDS: &[&str] = &["identifier", "shorthand_property_identifier_pattern"];
const TRANSPARENT_KINDS: &[&str] = &[
    "parenthesized_expression",
    "non_null_expression",
    "as_expression",
    "satisfies_expression",
];

impl PolynomialGrammar for JavaScript {
    fn loop_shape<'a>(
        &self,
        node: Node<'a>,
        source: &[u8],
        accumulator: Option<&str>,
    ) -> Option<LoopShape<'a>> {
        match node.kind() {
            "for_in_statement" => Some(for_of_loop(node, source)),
            "for_statement" => Some(index_loop(node, source)),
            "while_statement" | "do_statement" => Some(
                LoopShape::new(node, Collection::Unknown)
                    .inner([field(node, "condition"), field(node, "body")]),
            ),
            "call_expression" => method_call(node, source, accumulator),
            "assignment_expression" => self_copy(node, source),
            "array" | "object" => accumulator_spread(node, source, accumulator?),
            _ => None,
        }
    }

    fn starts_scope(&self, node: Node<'_>) -> bool {
        SCOPE_KINDS.contains(&node.kind())
    }

    fn pushed_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String> {
        let (receiver, method) = member_call(node, source)?;
        matches!(method, "push" | "unshift").then(|| compact(receiver, source))
    }

    fn drained_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String> {
        let (receiver, method) = member_call(node, source)?;
        matches!(method, "pop" | "shift" | "splice").then(|| compact(receiver, source))
    }
}

fn for_of_loop<'a>(node: Node<'a>, source: &[u8]) -> LoopShape<'a> {
    let right = field(node, "right");
    let collection = right.map_or(Collection::Unknown, |right| collection(right, source));

    LoopShape::new(node, collection)
        .outer([right])
        .inner([field(node, "body")])
        .elements(names_in(field(node, "left"), BINDING_KINDS, source))
}

fn index_loop<'a>(node: Node<'a>, source: &[u8]) -> LoopShape<'a> {
    let initializer = field(node, "initializer");
    let counters = names_in(initializer, &["identifier"], source)
        .into_iter()
        .take(1)
        .collect::<Vec<_>>();
    let bound =
        field(node, "condition").and_then(|condition| loop_bound(condition, &counters, source));
    let start = start_value(initializer);
    let collection = match (bound, start) {
        (Some(Bound::Upper(bound)), _) => {
            bound_collection(run_length(bound, start, source), source)
        }
        (Some(Bound::Start), Some(start)) => bound_collection(start, source),
        _ => Collection::Unknown,
    };

    LoopShape::new(node, collection)
        .outer([initializer])
        .inner([
            field(node, "condition"),
            field(node, "increment"),
            field(node, "body"),
        ])
        .counters(counters)
}

enum Bound<'a> {
    Upper(Node<'a>),
    Start,
}

/// `i < X` and `X > i` bound the loop by X; `i >= 0` and `0 < i` count down from the start.
fn loop_bound<'a>(condition: Node<'a>, counters: &[String], source: &[u8]) -> Option<Bound<'a>> {
    let condition = unwrap_statement(condition)?;
    let operator = text(field(condition, "operator")?, source);
    let left = field(condition, "left")?;
    let right = field(condition, "right")?;
    let is_counter = |side: Node<'_>| counters.iter().any(|c| c == text(side, source));

    match operator {
        "<" | "<=" | "!=" | "!==" if is_counter(left) => Some(Bound::Upper(right)),
        ">" | ">=" if is_counter(right) => Some(Bound::Upper(left)),
        ">" | ">=" if is_counter(left) => Some(Bound::Start),
        "<" | "<=" if is_counter(right) => Some(Bound::Start),
        _ => None,
    }
}

fn unwrap_statement(node: Node<'_>) -> Option<Node<'_>> {
    if node.kind() == "expression_statement" {
        first_named_child(node)
    } else {
        Some(node)
    }
}

fn start_value(initializer: Option<Node<'_>>) -> Option<Node<'_>> {
    let init = initializer.and_then(unwrap_statement)?;

    match init.kind() {
        "lexical_declaration" | "variable_declaration" => field(init.named_child(0)?, "value"),
        "assignment_expression" => field(init, "right"),
        _ => None,
    }
}

fn bound_collection(bound: Node<'_>, source: &[u8]) -> Collection {
    if bound.kind() == "binary_expression" {
        return field(bound, "left").map_or(Collection::Unknown, |left| collection(left, source));
    }

    collection(bound, source)
}

fn collection(node: Node<'_>, source: &[u8]) -> Collection {
    match node.kind() {
        kind if TRANSPARENT_KINDS.contains(&kind) => {
            first_named_child(node).map_or(Collection::Unknown, |inner| collection(inner, source))
        }
        "identifier" | "this" | "subscript_expression" => chain_key(node, source),
        "member_expression" => member_collection(node, source),
        "call_expression" => call_collection(node, source),
        "array" => spread_collection(node, source),
        "string" | "template_string" | "number" => Collection::Constant,
        _ => Collection::Unknown,
    }
}

fn member_collection(node: Node<'_>, source: &[u8]) -> Collection {
    match (field(node, "object"), field(node, "property")) {
        (Some(object), Some(property)) if text(property, source) == "length" => {
            collection(object, source)
        }
        _ => chain_key(node, source),
    }
}

fn call_collection(node: Node<'_>, source: &[u8]) -> Collection {
    let function = field(node, "function");
    let first_argument = field(node, "arguments").and_then(first_named_child);

    let wraps = function.is_some_and(|f| WRAPPING_FUNCTIONS.contains(&compact(f, source).as_str()));
    if let (true, Some(argument)) = (wraps, first_argument) {
        return collection(argument, source);
    }

    match member_call(node, source) {
        Some((_, "slice")) if argument_count(node) > 1 => Collection::Unknown,
        Some((receiver, method)) if WRAPPING_METHODS.contains(&method) => {
            collection(receiver, source)
        }
        _ => Collection::Unknown,
    }
}

fn argument_count(call: Node<'_>) -> usize {
    field(call, "arguments").map_or(0, |arguments| arguments.named_child_count())
}

fn spread_collection(array: Node<'_>, source: &[u8]) -> Collection {
    match named_children(array).as_slice() {
        [only] if only.kind() == "spread_element" => {
            first_named_child(*only).map_or(Collection::Unknown, |inner| collection(inner, source))
        }
        _ => Collection::Constant,
    }
}

fn member_call<'a, 's>(node: Node<'a>, source: &'s [u8]) -> Option<(Node<'a>, &'s str)> {
    if node.kind() != "call_expression" {
        return None;
    }

    let function = field(node, "function")?;
    if function.kind() != "member_expression" {
        return None;
    }

    Some((
        field(function, "object")?,
        text(field(function, "property")?, source),
    ))
}

fn method_call<'a>(
    node: Node<'a>,
    source: &[u8],
    accumulator: Option<&str>,
) -> Option<LoopShape<'a>> {
    let (receiver, method) = member_call(node, source)?;
    let property = field(field(node, "function")?, "property")?;

    if method == "concat" && accumulator.is_some_and(|acc| acc == compact(receiver, source)) {
        return Some(LoopShape::new(node, Collection::Copy).headed_at(property));
    }

    if !ITERATION_METHODS.contains(&method) {
        return None;
    }

    let arguments = field(node, "arguments")
        .map(named_children)
        .unwrap_or_default();
    let callback = arguments
        .first()
        .copied()
        .filter(|a| CALLBACK_KINDS.contains(&a.kind()));
    let others = arguments
        .iter()
        .copied()
        .filter(|a| Some(*a) != callback)
        .map(Some);
    let shape = LoopShape::new(node, collection(receiver, source))
        .headed_at(property)
        .outer([field(node, "function")])
        .outer(others);

    Some(match callback {
        Some(callback) => with_callback(
            shape,
            callback,
            ACCUMULATING_METHODS.contains(&method),
            source,
        ),
        None => shape,
    })
}

fn with_callback<'a>(
    shape: LoopShape<'a>,
    callback: Node<'a>,
    accumulates: bool,
    source: &[u8],
) -> LoopShape<'a> {
    let parameters = field(callback, "parameters").or_else(|| field(callback, "parameter"));
    let mut names = parameters
        .map(named_children)
        .unwrap_or_default()
        .into_iter();
    let mut take = || {
        names
            .next()
            .map(|p| names_in(Some(p), BINDING_KINDS, source))
            .unwrap_or_default()
    };
    let accumulator = if accumulates {
        take().into_iter().next()
    } else {
        None
    };
    let elements = take();
    let counters = take();

    let mut shape = shape
        .inner([field(callback, "body")])
        .elements(elements)
        .counters(counters);
    shape.accumulator = accumulator;
    shape
}

fn self_copy<'a>(node: Node<'a>, source: &[u8]) -> Option<LoopShape<'a>> {
    let target = compact(field(node, "left")?, source);
    let value = field(node, "right")?;
    let copies = match value.kind() {
        "array" => spreads(value, &target, source),
        _ => member_call(value, source).is_some_and(|(receiver, method)| {
            method == "concat" && compact(receiver, source) == target
        }),
    };

    copies.then(|| LoopShape::new(node, Collection::Copy))
}

fn accumulator_spread<'a>(
    node: Node<'a>,
    source: &[u8],
    accumulator: &str,
) -> Option<LoopShape<'a>> {
    spreads(node, accumulator, source).then(|| LoopShape::new(node, Collection::Copy))
}

fn spreads(literal: Node<'_>, target: &str, source: &[u8]) -> bool {
    named_children(literal).into_iter().any(|child| {
        child.kind() == "spread_element"
            && first_named_child(child).is_some_and(|inner| compact(inner, source) == target)
    })
}
