use super::shape::{
    Collection, LoopShape, PolynomialGrammar, chain_key, compact, field, first_named_child,
    named_children, names_in, run_length, split_counter, text,
};
use tree_sitter::Node;

pub(super) struct Python;

const COMPREHENSIONS: &[&str] = &[
    "list_comprehension",
    "set_comprehension",
    "dictionary_comprehension",
    "generator_expression",
];
const WRAPPING_FUNCTIONS: &[&str] = &[
    "enumerate",
    "zip",
    "sorted",
    "reversed",
    "list",
    "tuple",
    "len",
];
const WRAPPING_METHODS: &[&str] = &["items", "keys", "values"];
const SCOPE_KINDS: &[&str] = &["function_definition", "lambda"];

impl PolynomialGrammar for Python {
    fn loop_shape<'a>(
        &self,
        node: Node<'a>,
        source: &[u8],
        _accumulator: Option<&str>,
    ) -> Option<LoopShape<'a>> {
        match node.kind() {
            "for_statement" => Some(
                iteration(node, source)
                    .outer([field(node, "alternative")])
                    .inner([field(node, "body")]),
            ),
            "for_in_clause" => Some(iteration(node, source).inner(clause_scope(node))),
            "while_statement" => Some(
                LoopShape::new(node, Collection::Unknown)
                    .outer([field(node, "alternative")])
                    .inner([field(node, "condition"), field(node, "body")]),
            ),
            "call" => list_sum(node, source),
            _ => None,
        }
    }

    fn starts_scope(&self, node: Node<'_>) -> bool {
        SCOPE_KINDS.contains(&node.kind())
    }

    fn pushed_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String> {
        let (receiver, method) = method_call(node, source)?;
        (method == "append").then(|| compact(receiver, source))
    }

    fn drained_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String> {
        let (receiver, method) = method_call(node, source)?;
        matches!(method, "pop" | "popleft" | "clear").then(|| compact(receiver, source))
    }

    fn entry_children<'a>(&self, node: Node<'a>) -> Option<Vec<Node<'a>>> {
        if !COMPREHENSIONS.contains(&node.kind()) {
            return None;
        }

        Some(
            named_children(node)
                .into_iter()
                .find(|child| child.kind() == "for_in_clause")
                .into_iter()
                .collect(),
        )
    }
}

fn iteration<'a>(node: Node<'a>, source: &[u8]) -> LoopShape<'a> {
    let right = field(node, "right");
    let names = names_in(field(node, "left"), &["identifier"], source);
    let called = right.and_then(|right| called_name(right, source));
    let (counters, elements) = match called {
        Some("range") => (names, Vec::new()),
        Some("enumerate") => split_counter(names),
        _ => (Vec::new(), names),
    };
    let collection = right.map_or(Collection::Unknown, |right| collection(right, source));

    LoopShape::new(node, collection)
        .outer([right])
        .counters(counters)
        .elements(elements)
}

/// Later clauses and the comprehension's body run once per item of this clause.
fn clause_scope(clause: Node<'_>) -> Vec<Option<Node<'_>>> {
    let mut scope = Vec::new();
    let mut next = clause.next_named_sibling();

    while let Some(sibling) = next {
        match sibling.kind() {
            "for_in_clause" => return [scope, vec![Some(sibling)]].concat(),
            "if_clause" => scope.push(Some(sibling)),
            _ => {}
        }

        next = sibling.next_named_sibling();
    }

    scope.push(clause.parent().and_then(|parent| field(parent, "body")));
    scope
}

fn called_name<'s>(node: Node<'_>, source: &'s [u8]) -> Option<&'s str> {
    (node.kind() == "call").then(|| field(node, "function").map(|f| text(f, source)))?
}

fn collection(node: Node<'_>, source: &[u8]) -> Collection {
    match node.kind() {
        "identifier" | "attribute" => chain_key(node, source),
        "subscript" if is_window(node, source) => Collection::Unknown,
        "subscript" => field(node, "value").map_or(Collection::Unknown, |v| collection(v, source)),
        "parenthesized_expression" => {
            first_named_child(node).map_or(Collection::Unknown, |inner| collection(inner, source))
        }
        "binary_operator" => {
            field(node, "left").map_or(Collection::Unknown, |l| collection(l, source))
        }
        "call" => call_collection(node, source),
        "integer" | "string" | "list" | "tuple" | "set" | "dictionary" => Collection::Constant,
        _ => Collection::Unknown,
    }
}

fn call_collection(node: Node<'_>, source: &[u8]) -> Collection {
    let arguments = positional_arguments(node);

    if let Some((receiver, method)) = method_call(node, source) {
        return if WRAPPING_METHODS.contains(&method) {
            collection(receiver, source)
        } else {
            Collection::Unknown
        };
    }

    let wrapped = match (called_name(node, source), arguments.as_slice()) {
        (Some("range"), [only]) => Some(*only),
        (Some("range"), [start, stop, ..]) => Some(run_length(*stop, Some(*start), source)),
        (Some(name), [first, ..]) if WRAPPING_FUNCTIONS.contains(&name) => Some(*first),
        _ => None,
    };
    wrapped.map_or(Collection::Unknown, |inner| collection(inner, source))
}

/// `xs[i:i + k]` is a window of `xs`, not the whole list.
fn is_window(subscript: Node<'_>, source: &[u8]) -> bool {
    field(subscript, "subscript")
        .filter(|slice| slice.kind() == "slice")
        .is_some_and(|slice| {
            let bounds = compact(slice, source);
            let mut parts = bounds.split(':');
            parts.next().is_some_and(|start| !start.is_empty())
                && parts.next().is_some_and(|stop| !stop.is_empty())
        })
}

fn positional_arguments(call: Node<'_>) -> Vec<Node<'_>> {
    field(call, "arguments")
        .map(named_children)
        .unwrap_or_default()
        .into_iter()
        .filter(|argument| argument.kind() != "keyword_argument")
        .collect()
}

fn method_call<'a, 's>(node: Node<'a>, source: &'s [u8]) -> Option<(Node<'a>, &'s str)> {
    let function = field(node, "function").filter(|_| node.kind() == "call")?;
    if function.kind() != "attribute" {
        return None;
    }

    Some((
        field(function, "object")?,
        text(field(function, "attribute")?, source),
    ))
}

/// `sum(lists, [])` concatenates lists one copy at a time (Ruff RUF017).
fn list_sum<'a>(node: Node<'a>, source: &[u8]) -> Option<LoopShape<'a>> {
    if called_name(node, source) != Some("sum") {
        return None;
    }

    let arguments = field(node, "arguments")
        .map(named_children)
        .unwrap_or_default();
    let [summed, start] = arguments.as_slice() else {
        return None;
    };
    let start = match start.kind() {
        "keyword_argument" => field(*start, "value")?,
        _ => *start,
    };
    if start.kind() != "list" {
        return None;
    }

    let mut shape = LoopShape::new(node, collection(*summed, source)).outer([Some(*summed)]);
    shape.passes = 2;
    Some(shape)
}
