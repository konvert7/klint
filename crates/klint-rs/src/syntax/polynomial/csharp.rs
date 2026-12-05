use super::shape::{
    Collection, LoopShape, PolynomialGrammar, chain_key, compact, field, first_named_child,
    named_children, names_in, run_length, text,
};
use tree_sitter::Node;

pub(super) struct CSharp;

const ITERATION_METHODS: &[&str] = &[
    "ForEach",
    "Select",
    "SelectMany",
    "Where",
    "Any",
    "All",
    "First",
    "FirstOrDefault",
    "Find",
    "FindIndex",
    "Exists",
    "Contains",
    "IndexOf",
];
const WRAPPING_MEMBERS: &[&str] = &[
    "Count",
    "Length",
    "Keys",
    "Values",
    "ToList",
    "ToArray",
    "AsEnumerable",
    "Where",
    "Select",
    "OrderBy",
    "OrderByDescending",
    "Reverse",
    "Skip",
    "Take",
    "Distinct",
];
const COPYING_METHODS: &[&str] = &["Concat", "Append"];
const SCOPE_KINDS: &[&str] = &[
    "method_declaration",
    "constructor_declaration",
    "local_function_statement",
    "lambda_expression",
    "anonymous_method_expression",
    "accessor_declaration",
];

impl PolynomialGrammar for CSharp {
    fn loop_shape<'a>(
        &self,
        node: Node<'a>,
        source: &[u8],
        _accumulator: Option<&str>,
    ) -> Option<LoopShape<'a>> {
        match node.kind() {
            "foreach_statement" => Some(foreach_loop(node, source)),
            "for_statement" => Some(index_loop(node, source)),
            "while_statement" | "do_statement" => Some(
                LoopShape::new(node, Collection::Unknown)
                    .inner([field(node, "condition"), field(node, "body")]),
            ),
            "invocation_expression" => method_call(node, source),
            "assignment_expression" => self_copy(node, source),
            _ => None,
        }
    }

    fn starts_scope(&self, node: Node<'_>) -> bool {
        SCOPE_KINDS.contains(&node.kind())
    }

    fn pushed_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String> {
        let (receiver, method) = member_call(node, source)?;
        matches!(method, "Add" | "Insert").then(|| compact(receiver, source))
    }

    fn drained_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String> {
        let (receiver, method) = member_call(node, source)?;
        matches!(
            method,
            "Pop" | "Dequeue" | "RemoveAt" | "RemoveRange" | "Clear"
        )
        .then(|| compact(receiver, source))
    }
}

fn foreach_loop<'a>(node: Node<'a>, source: &[u8]) -> LoopShape<'a> {
    let right = field(node, "right");
    let collection = right.map_or(Collection::Unknown, |right| collection(right, source));

    LoopShape::new(node, collection)
        .outer([right])
        .inner([field(node, "body")])
        .elements(names_in(field(node, "left"), &["identifier"], source))
}

fn index_loop<'a>(node: Node<'a>, source: &[u8]) -> LoopShape<'a> {
    let initializer = field(node, "initializer");
    let declarator = initializer.and_then(|init| {
        init.named_children(&mut init.walk())
            .find(|c| c.kind() == "variable_declarator")
    });
    let counters = declarator
        .and_then(|declarator| field(declarator, "name"))
        .map(|name| vec![text(name, source).to_string()])
        .unwrap_or_default();
    let start = declarator.and_then(|d| named_children(d).into_iter().skip(1).last());
    let bound =
        field(node, "condition").and_then(|condition| upper_bound(condition, &counters, source));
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
        "parenthesized_expression" | "element_access_expression" => {
            first_named_child(node).map_or(Collection::Unknown, |inner| collection(inner, source))
        }
        "identifier" | "this_expression" | "this" => chain_key(node, source),
        "member_access_expression" => unwrap_member(node, node, source),
        "invocation_expression" => field(node, "function")
            .filter(|f| f.kind() == "member_access_expression")
            .map_or(Collection::Unknown, |f| unwrap_member(f, node, source)),
        "binary_expression" => {
            field(node, "left").map_or(Collection::Unknown, |l| collection(l, source))
        }
        "integer_literal"
        | "string_literal"
        | "array_creation_expression"
        | "implicit_array_creation_expression"
        | "initializer_expression" => Collection::Constant,
        _ => Collection::Unknown,
    }
}

fn unwrap_member(member: Node<'_>, whole: Node<'_>, source: &[u8]) -> Collection {
    let (Some(object), Some(name)) = (field(member, "expression"), field(member, "name")) else {
        return Collection::Unknown;
    };

    if WRAPPING_MEMBERS.contains(&text(name, source)) {
        collection(object, source)
    } else {
        chain_key(whole, source)
    }
}

fn member_call<'a, 's>(node: Node<'a>, source: &'s [u8]) -> Option<(Node<'a>, &'s str)> {
    let function = field(node, "function").filter(|_| node.kind() == "invocation_expression")?;
    if function.kind() != "member_access_expression" {
        return None;
    }

    Some((
        field(function, "expression")?,
        text(field(function, "name")?, source),
    ))
}

fn method_call<'a>(node: Node<'a>, source: &[u8]) -> Option<LoopShape<'a>> {
    let (receiver, method) = member_call(node, source)?;
    if !ITERATION_METHODS.contains(&method) {
        return None;
    }

    let arguments = field(node, "arguments")
        .map(named_children)
        .unwrap_or_default();
    let lambda = arguments
        .iter()
        .filter_map(|argument| first_named_child(*argument))
        .find(|value| value.kind() == "lambda_expression");
    let shape = LoopShape::new(node, collection(receiver, source))
        .headed_at(field(field(node, "function")?, "name")?)
        .outer([field(node, "function")])
        .outer(
            arguments
                .iter()
                .copied()
                .filter(|a| first_named_child(*a) != lambda)
                .map(Some),
        );

    Some(match lambda {
        Some(lambda) => shape
            .inner([field(lambda, "body")])
            .elements(lambda_parameters(lambda, source)),
        None => shape,
    })
}

fn lambda_parameters(lambda: Node<'_>, source: &[u8]) -> Vec<String> {
    names_in(
        field(lambda, "parameters"),
        &["identifier", "implicit_parameter"],
        source,
    )
}

/// `acc = acc.Concat(x).ToList()` copies the whole accumulator on every pass.
fn self_copy<'a>(node: Node<'a>, source: &[u8]) -> Option<LoopShape<'a>> {
    let target = compact(field(node, "left")?, source);
    let mut value = field(node, "right")?;

    while let Some((receiver, method)) = member_call(value, source) {
        if COPYING_METHODS.contains(&method) && compact(receiver, source) == target {
            return Some(LoopShape::new(node, Collection::Copy));
        }

        value = receiver;
    }

    None
}
