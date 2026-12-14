use super::shape::{
    Collection, LoopShape, PolynomialGrammar, compact, field, first_named_child, named_children,
    names_in, run_length, text,
};
use tree_sitter::Node;

pub(super) struct Cpp;

/// Free `<algorithm>` functions that walk the whole range they are given.
/// Member `find`/`count`/`contains` are left out: without types they are
/// usually `map`/`set` lookups.
const SCANNING_ALGORITHMS: &[&str] = &[
    "find",
    "find_if",
    "find_if_not",
    "count",
    "count_if",
    "any_of",
    "all_of",
    "none_of",
    "for_each",
];
const ALGORITHM_NAMESPACES: &[&str] = &["std::", "std::ranges::"];
const WRAPPING_MEMBERS: &[&str] = &[
    "size", "length", "begin", "end", "cbegin", "cend", "rbegin", "rend",
];
const PUSHING_MEMBERS: &[&str] = &[
    "push_back",
    "emplace_back",
    "push_front",
    "emplace_front",
    "insert",
    "emplace",
    "push",
];
const DRAINING_MEMBERS: &[&str] = &["pop_back", "pop_front", "pop", "erase", "clear"];
const SCOPE_KINDS: &[&str] = &["function_definition", "lambda_expression"];

impl PolynomialGrammar for Cpp {
    fn loop_shape<'a>(
        &self,
        node: Node<'a>,
        source: &[u8],
        _accumulator: Option<&str>,
    ) -> Option<LoopShape<'a>> {
        match node.kind() {
            "for_range_loop" => Some(range_loop(node, source)),
            "for_statement" => Some(index_loop(node, source)),
            "while_statement" | "do_statement" => Some(
                LoopShape::new(node, Collection::Unknown)
                    .inner([field(node, "condition"), field(node, "body")]),
            ),
            "call_expression" => algorithm_call(node, source),
            _ => None,
        }
    }

    fn starts_scope(&self, node: Node<'_>) -> bool {
        SCOPE_KINDS.contains(&node.kind())
    }

    fn pushed_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String> {
        let (receiver, member) = member_call(node, source)?;
        PUSHING_MEMBERS
            .contains(&member)
            .then(|| key(receiver, source))
    }

    fn drained_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String> {
        let (receiver, member) = member_call(node, source)?;
        DRAINING_MEMBERS
            .contains(&member)
            .then(|| key(receiver, source))
    }

    fn declared_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String> {
        let (name, _) = declared_variable(node)?;
        (name.kind() == "identifier").then(|| key(name, source))
    }
}

/// `u->roles` keys as `u.roles`, so its root is the element `u`.
fn key(node: Node<'_>, source: &[u8]) -> String {
    compact(node, source).replace("->", ".")
}

fn chain_key(node: Node<'_>, source: &[u8]) -> Collection {
    let key = key(node, source);

    if key.contains(['(', '{']) {
        Collection::Unknown
    } else {
        Collection::Named(key)
    }
}

fn range_loop<'a>(node: Node<'a>, source: &[u8]) -> LoopShape<'a> {
    let right = field(node, "right");
    let collection = right.map_or(Collection::Unknown, |right| collection(right, source));

    LoopShape::new(node, collection)
        .outer([right])
        .inner([field(node, "body")])
        .elements(names_in(field(node, "declarator"), &["identifier"], source))
}

fn index_loop<'a>(node: Node<'a>, source: &[u8]) -> LoopShape<'a> {
    let initializer = field(node, "initializer");
    let condition = field(node, "condition");
    let initialized = initializer.map(initialized_names).unwrap_or_default();
    let (counter, start) = tested_counter(&initialized, condition, source).unzip();
    let counters: Vec<String> = counter
        .map(|name| text(name, source).to_string())
        .into_iter()
        .collect();
    let bound = condition
        .and_then(|condition| upper_bound(condition, &counters, source))
        .map(|bound| initial_value(bound, &initialized, source));
    let collection = bound.map_or(Collection::Unknown, |bound| {
        collection(run_length(bound, start, source), source)
    });

    LoopShape::new(node, collection)
        .outer([initializer])
        .inner([
            field(node, "condition"),
            field(node, "update"),
            field(node, "body"),
        ])
        .counters(counters)
}

/// Each (name, value) a for-loop initializer sets: `int i = 0, n = 5` or `i = 0`.
fn initialized_names(initializer: Node<'_>) -> Vec<(Node<'_>, Node<'_>)> {
    match initializer.kind() {
        "declaration" => named_children(initializer)
            .into_iter()
            .filter_map(declared_variable)
            .filter_map(|(name, value)| Some((name, value?)))
            .collect(),
        "assignment_expression" => field(initializer, "left")
            .zip(field(initializer, "right"))
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

/// The counter the condition tests, and its start value: `i` in
/// `int sum = 1, i = 0; i < n` or `i = 0; i < n`.
fn tested_counter<'a>(
    initialized: &[(Node<'a>, Node<'a>)],
    condition: Option<Node<'_>>,
    source: &[u8],
) -> Option<(Node<'a>, Node<'a>)> {
    let is_tested = |name: Node<'_>| {
        let counters = [text(name, source).to_string()];
        condition.is_some_and(|condition| upper_bound(condition, &counters, source).is_some())
    };

    initialized
        .iter()
        .copied()
        .find(|(name, _)| is_tested(*name))
        .or(initialized.first().copied())
        .filter(|(name, _)| name.kind() == "identifier")
}

/// `n` in `i = 0, n = xs.size(); i < n` stands for `xs.size()`.
fn initial_value<'a>(
    bound: Node<'a>,
    initialized: &[(Node<'a>, Node<'a>)],
    source: &[u8],
) -> Node<'a> {
    initialized
        .iter()
        .find(|(name, _)| text(*name, source) == text(bound, source))
        .map_or(bound, |(_, value)| *value)
}

/// The name and initial value of one declarator: `x` in `int x;`, or `x`
/// and `0` in `int x = 0;` under a declaration.
fn declared_variable(node: Node<'_>) -> Option<(Node<'_>, Option<Node<'_>>)> {
    if node.parent()?.kind() != "declaration" {
        return None;
    }

    match node.kind() {
        "identifier" => Some((node, None)),
        "init_declarator" => Some((field(node, "declarator")?, field(node, "value"))),
        _ => None,
    }
}

fn upper_bound<'a>(condition: Node<'a>, counters: &[String], source: &[u8]) -> Option<Node<'a>> {
    let operator = text(field(condition, "operator")?, source);
    let left = field(condition, "left")?;
    let right = field(condition, "right")?;
    let is_counter = |side: Node<'_>| counters.iter().any(|c| c == text(side, source));

    match operator {
        "<" | "<=" | "!=" if is_counter(left) => Some(right),
        ">" | ">=" if is_counter(right) => Some(left),
        _ => None,
    }
}

fn collection(node: Node<'_>, source: &[u8]) -> Collection {
    match node.kind() {
        "parenthesized_expression" | "subscript_expression" | "pointer_expression" => {
            first_named_child(node).map_or(Collection::Unknown, |inner| collection(inner, source))
        }
        "identifier" | "this" | "field_expression" => chain_key(node, source),
        "call_expression" => member_call(node, source)
            .filter(|(_, member)| WRAPPING_MEMBERS.contains(member))
            .map_or(Collection::Unknown, |(receiver, _)| {
                collection(receiver, source)
            }),
        "binary_expression" => {
            field(node, "left").map_or(Collection::Unknown, |l| collection(l, source))
        }
        "number_literal"
        | "string_literal"
        | "raw_string_literal"
        | "char_literal"
        | "concatenated_string"
        | "initializer_list" => Collection::Constant,
        _ => Collection::Unknown,
    }
}

fn member_call<'a, 's>(node: Node<'a>, source: &'s [u8]) -> Option<(Node<'a>, &'s str)> {
    let function = field(node, "function").filter(|_| node.kind() == "call_expression")?;
    if function.kind() != "field_expression" {
        return None;
    }

    Some((
        field(function, "argument")?,
        text(field(function, "field")?, source),
    ))
}

/// `std::find(...)`, `std::ranges::find(...)`, or a bare `find(xs.begin(), ...)`
/// under `using namespace std`, which an iterator pair marks as the algorithm.
fn is_scanning_algorithm(name: &str, range: Option<Node<'_>>, source: &[u8]) -> bool {
    let qualified = ALGORITHM_NAMESPACES.iter().any(|namespace| {
        name.strip_prefix(namespace)
            .is_some_and(|algorithm| SCANNING_ALGORITHMS.contains(&algorithm))
    });
    let from_begin = range
        .and_then(|range| member_call(range, source))
        .is_some_and(|(_, member)| matches!(member, "begin" | "cbegin"));

    qualified || (SCANNING_ALGORITHMS.contains(&name) && from_begin)
}

/// `std::find(xs.begin(), xs.end(), x)` or `std::ranges::any_of(xs, pred)`.
fn algorithm_call<'a>(node: Node<'a>, source: &[u8]) -> Option<LoopShape<'a>> {
    let function = field(node, "function")?;
    let arguments = field(node, "arguments")
        .map(named_children)
        .unwrap_or_default();
    let range = arguments.first().copied();
    if !is_scanning_algorithm(&compact(function, source), range, source) {
        return None;
    }

    let lambda = arguments
        .iter()
        .copied()
        .find(|argument| argument.kind() == "lambda_expression");
    let shape = LoopShape::new(
        node,
        range.map_or(Collection::Unknown, |range| collection(range, source)),
    )
    .outer(
        arguments
            .iter()
            .copied()
            .filter(|argument| Some(*argument) != lambda)
            .map(Some),
    );

    Some(match lambda {
        Some(lambda) => shape.inner([field(lambda, "body")]).elements(names_in(
            field(lambda, "declarator").and_then(|d| field(d, "parameters")),
            &["identifier"],
            source,
        )),
        None => shape,
    })
}
