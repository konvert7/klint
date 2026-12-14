use std::ops::Range;

use tree_sitter::Node;

/// What one loop iterates, reduced to the canonical root of the collection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Collection {
    Constant,
    Unknown,
    Named(String),
    Copy,
}

/// One loop, hidden scan or accumulator copy, as a language adapter sees it:
/// `outer` runs once around the loop, `inner` runs once per iteration.
pub(super) struct LoopShape<'a> {
    pub node: Node<'a>,
    pub head: Range<usize>,
    pub line: usize,
    pub collection: Collection,
    pub passes: u32,
    pub elements: Vec<String>,
    pub counters: Vec<String>,
    pub accumulator: Option<String>,
    pub outer: Vec<Node<'a>>,
    pub inner: Vec<Node<'a>>,
}

impl<'a> LoopShape<'a> {
    pub(super) fn new(node: Node<'a>, collection: Collection) -> Self {
        Self {
            node,
            head: node.byte_range(),
            line: node.start_position().row + 1,
            collection,
            passes: 1,
            elements: Vec::new(),
            counters: Vec::new(),
            accumulator: None,
            outer: Vec::new(),
            inner: Vec::new(),
        }
    }

    pub(super) fn outer(mut self, nodes: impl IntoIterator<Item = Option<Node<'a>>>) -> Self {
        self.outer.extend(nodes.into_iter().flatten());
        self
    }

    pub(super) fn inner(mut self, nodes: impl IntoIterator<Item = Option<Node<'a>>>) -> Self {
        self.inner.extend(nodes.into_iter().flatten());
        self
    }

    pub(super) fn elements(mut self, names: Vec<String>) -> Self {
        self.elements = names;
        self
    }

    pub(super) fn counters(mut self, names: Vec<String>) -> Self {
        self.counters = names;
        self
    }

    pub(super) fn headed_at(mut self, name: Node<'_>) -> Self {
        if name.start_position().row != self.node.start_position().row {
            self.head = name.start_byte()..self.node.end_byte();
            self.line = name.start_position().row + 1;
        }

        self
    }
}

pub(super) trait PolynomialGrammar: Sync {
    fn loop_shape<'a>(
        &self,
        node: Node<'a>,
        source: &[u8],
        accumulator: Option<&str>,
    ) -> Option<LoopShape<'a>>;

    fn starts_scope(&self, node: Node<'_>) -> bool;

    fn pushed_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String>;

    /// The collection a `Y.pop()`-style call takes items out of.
    fn drained_collection(&self, node: Node<'_>, source: &[u8]) -> Option<String>;

    /// The collection a local declaration creates, so a loop that declares it
    /// in its body starts it empty on every pass.
    fn declared_collection(&self, _node: Node<'_>, _source: &[u8]) -> Option<String> {
        None
    }

    fn entry_children<'a>(&self, _node: Node<'a>) -> Option<Vec<Node<'a>>> {
        None
    }
}

pub(super) fn named_children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}

pub(super) fn text<'s>(node: Node<'_>, source: &'s [u8]) -> &'s str {
    node.utf8_text(source).unwrap_or("")
}

pub(super) fn compact(node: Node<'_>, source: &[u8]) -> String {
    text(node, source)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .replace("?.", ".")
}

/// A member chain such as `this.rows` or `self.items` names a collection; a
/// chain through a call or a trailing closure does not.
pub(super) fn chain_key(node: Node<'_>, source: &[u8]) -> Collection {
    let key = compact(node, source);

    if key.contains(['(', '{']) {
        Collection::Unknown
    } else {
        Collection::Named(key)
    }
}

pub(super) fn names_in(node: Option<Node<'_>>, kinds: &[&str], source: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    let mut pending: Vec<Node<'_>> = node.into_iter().collect();

    while let Some(current) = pending.pop() {
        if kinds.contains(&current.kind()) {
            names.push(text(current, source).to_string());
        }

        let mut children = named_children(current);
        children.reverse();
        pending.extend(children);
    }

    names
}

pub(super) fn first_named_child(node: Node<'_>) -> Option<Node<'_>> {
    node.named_child(0)
}

pub(super) fn child_of_kind<'a>(node: Node<'a>, kinds: &[&str]) -> Option<Node<'a>> {
    named_children(node)
        .into_iter()
        .find(|child| kinds.contains(&child.kind()))
}

pub(super) fn field<'a>(node: Node<'a>, name: &str) -> Option<Node<'a>> {
    node.child_by_field_name(name)
}

/// The first name of a pattern counts the loop (`i` in `(i, x)`); the rest
/// are elements.
pub(super) fn split_counter(mut names: Vec<String>) -> (Vec<String>, Vec<String>) {
    if names.is_empty() {
        return (Vec::new(), Vec::new());
    }

    let rest = names.split_off(1);
    (names, rest)
}

/// `k < i + len` with `k` starting at `i` runs `len` times, not up to `i`;
/// `len + i` already keys by `len`, its left side.
pub(super) fn run_length<'a>(bound: Node<'a>, start: Option<Node<'_>>, source: &[u8]) -> Node<'a> {
    let start = start.map(|start| compact(start, source));
    let is_start = |side: Node<'_>| start.as_deref() == Some(compact(side, source).as_str());
    let adds = field(bound, "operator").is_some_and(|operator| text(operator, source) == "+");

    match (field(bound, "left"), field(bound, "right")) {
        (Some(left), Some(right)) if adds && is_start(left) => right,
        _ => bound,
    }
}
