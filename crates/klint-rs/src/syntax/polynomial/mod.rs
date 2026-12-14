mod cpp;
mod csharp;
mod javascript;
mod python;
mod rust;
mod shape;
mod swift;

use std::ops::Range;

use crate::syntax::SourceLanguage;
use shape::{Collection, LoopShape, PolynomialGrammar, named_children};
use tree_sitter::Node;

static JAVASCRIPT: javascript::JavaScript = javascript::JavaScript;
static PYTHON: python::Python = python::Python;
static RUST: rust::Rust = rust::Rust;
static CSHARP: csharp::CSharp = csharp::CSharp;
static SWIFT: swift::Swift = swift::Swift;
static CPP: cpp::Cpp = cpp::Cpp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PolynomialSettings {
    pub degree: u32,
    pub unrelated: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct PolynomialFinding {
    pub line: usize,
    pub bytes: Range<usize>,
    pub degree: u32,
    pub inputs: Vec<String>,
}

pub(crate) fn polynomial_findings(
    root: Node<'_>,
    source: &[u8],
    language: SourceLanguage,
    settings: PolynomialSettings,
) -> Vec<PolynomialFinding> {
    let grammar = grammar_for(language);
    let mut walk = Walk {
        grammar,
        source,
        settings,
        pushes: collect_calls(root, |node| grammar.pushed_collection(node, source)),
        drains: collect_calls(root, |node| grammar.drained_collection(node, source)),
        declarations: collect_calls(root, |node| grammar.declared_collection(node, source)),
        next_anonymous: 0,
        findings: Vec::new(),
    };
    walk.visit(root, &mut Vec::new());
    walk.findings.sort_by_key(|finding| finding.bytes.start);
    walk.findings
}

/// The loop model for a language.
fn grammar_for(language: SourceLanguage) -> &'static dyn PolynomialGrammar {
    match language {
        SourceLanguage::JavaScriptLike => &JAVASCRIPT,
        SourceLanguage::Python => &PYTHON,
        SourceLanguage::Rust => &RUST,
        SourceLanguage::CSharp => &CSHARP,
        SourceLanguage::Swift => &SWIFT,
        SourceLanguage::Cpp => &CPP,
    }
}

/// Every call `keyed` names a collection for, as (key, byte offset). Pushes
/// tie a scan of Y to the loop that fills it; drains (`Y.pop()`) mark Y as a
/// stack or queue the loop keeps small, and a declaration of Y in the loop
/// starts it empty on every pass; both undo that tie.
fn collect_calls(
    root: Node<'_>,
    keyed: impl Fn(Node<'_>) -> Option<String>,
) -> Vec<(String, usize)> {
    let mut calls = Vec::new();
    let mut pending = vec![root];

    while let Some(node) = pending.pop() {
        if let Some(key) = keyed(node) {
            calls.push((key, node.start_byte()));
        }

        pending.extend(named_children(node));
    }

    calls
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Group {
    Named(String),
    Anonymous(usize),
}

struct Frame {
    group: Group,
    key: Option<String>,
    elements: Vec<String>,
    counters: Vec<String>,
    accumulator: Option<String>,
    range: Range<usize>,
    traversal: bool,
    passes: u32,
}

struct Degree {
    value: u32,
    inputs: Vec<String>,
}

struct Walk<'s> {
    grammar: &'static dyn PolynomialGrammar,
    source: &'s [u8],
    settings: PolynomialSettings,
    pushes: Vec<(String, usize)>,
    drains: Vec<(String, usize)>,
    declarations: Vec<(String, usize)>,
    next_anonymous: usize,
    findings: Vec<PolynomialFinding>,
}

impl Walk<'_> {
    fn visit(&mut self, node: Node<'_>, stack: &mut Vec<Frame>) -> bool {
        if self.grammar.starts_scope(node) {
            self.visit_all(named_children(node), &mut Vec::new());

            return false;
        }

        let accumulator = stack.iter().rev().find_map(|f| f.accumulator.as_deref());
        if let Some(shape) = self.grammar.loop_shape(node, self.source, accumulator) {
            return self.visit_loop(shape, stack);
        }

        let children = self
            .grammar
            .entry_children(node)
            .unwrap_or_else(|| named_children(node));
        self.visit_all(children, stack)
    }

    fn visit_all(&mut self, nodes: Vec<Node<'_>>, stack: &mut Vec<Frame>) -> bool {
        nodes
            .into_iter()
            .fold(false, |reached, node| self.visit(node, stack) | reached)
    }

    fn visit_loop(&mut self, shape: LoopShape<'_>, stack: &mut Vec<Frame>) -> bool {
        let outer = self.visit_all(shape.outer.clone(), stack);
        let Some(frame) = self.frame(&shape, stack) else {
            return self.visit_all(shape.inner, stack) | outer;
        };

        stack.push(frame);
        let degree = self.degree(stack);
        let inner = self.visit_all(shape.inner.clone(), stack);
        stack.pop();
        let reaches = degree.value >= self.settings.degree;

        if reaches && !inner {
            self.report(&shape, degree);
        }

        reaches
    }

    fn report(&mut self, shape: &LoopShape<'_>, degree: Degree) {
        self.findings.push(PolynomialFinding {
            line: shape.line,
            bytes: shape.head.clone(),
            degree: degree.value,
            inputs: degree.inputs,
        });
    }

    fn frame(&mut self, shape: &LoopShape<'_>, stack: &[Frame]) -> Option<Frame> {
        let (group, traversal) = match &shape.collection {
            Collection::Constant => return None,
            Collection::Copy => (stack.last()?.group.clone(), false),
            Collection::Unknown => (self.anonymous_group(), false),
            Collection::Named(key) => (self.named_group(key, stack), is_traversal(key, stack)),
        };

        let key = match &shape.collection {
            Collection::Named(key) => Some(key.clone()),
            _ => None,
        };

        Some(Frame {
            group,
            key,
            elements: shape.elements.clone(),
            counters: shape.counters.clone(),
            accumulator: shape.accumulator.clone(),
            range: shape.node.byte_range(),
            traversal,
            passes: shape.passes,
        })
    }

    fn anonymous_group(&mut self) -> Group {
        self.next_anonymous += 1;
        Group::Anonymous(self.next_anonymous)
    }

    fn named_group(&self, key: &str, stack: &[Frame]) -> Group {
        let named = Group::Named(key.to_string());
        let by_counter = stack
            .iter()
            .rev()
            .find(|f| f.counters.iter().any(|c| c == key));
        let called_in = |calls: &[(String, usize)], frame: &Frame| {
            calls
                .iter()
                .any(|(called, at)| called == key && frame.range.contains(at))
        };
        let filled_by = || {
            stack.iter().rev().find(|frame| {
                called_in(&self.pushes, frame)
                    && !called_in(&self.drains, frame)
                    && !called_in(&self.declarations, frame)
            })
        };

        match by_counter {
            Some(frame) => frame.group.clone(),
            None if stack.iter().any(|frame| frame.group == named) => named,
            None => filled_by().map_or(named, |frame| frame.group.clone()),
        }
    }

    fn degree(&self, stack: &[Frame]) -> Degree {
        if self.settings.unrelated {
            return unrelated_degree(stack);
        }

        let best = stack
            .iter()
            .map(|frame| (passes_in(stack, &frame.group), &frame.group))
            .max_by_key(|(passes, _)| *passes);
        let Some((value, group)) = best else {
            return Degree {
                value: 0,
                inputs: Vec::new(),
            };
        };

        Degree {
            value,
            inputs: group_inputs(stack, group),
        }
    }
}

/// A group with no name of its own (a `while` loop, a call result) is named by
/// the collections scanned in it.
fn group_inputs(stack: &[Frame], group: &Group) -> Vec<String> {
    if let Group::Named(name) = group {
        return vec![name.clone()];
    }

    distinct(
        stack
            .iter()
            .filter(|frame| &frame.group == group)
            .filter_map(|frame| frame.key.as_ref()),
    )
}

fn passes_in(stack: &[Frame], group: &Group) -> u32 {
    stack
        .iter()
        .filter(|frame| &frame.group == group)
        .map(|frame| frame.passes)
        .sum()
}

fn unrelated_degree(stack: &[Frame]) -> Degree {
    let counted = stack.iter().filter(|frame| !frame.traversal);

    Degree {
        value: counted.clone().map(|frame| frame.passes).sum(),
        inputs: group_names(counted.map(|frame| &frame.group)),
    }
}

fn group_names<'g>(groups: impl IntoIterator<Item = &'g Group>) -> Vec<String> {
    distinct(groups.into_iter().filter_map(|group| match group {
        Group::Named(name) => Some(name),
        Group::Anonymous(_) => None,
    }))
}

fn distinct<'k>(names: impl IntoIterator<Item = &'k String>) -> Vec<String> {
    let mut unique: Vec<String> = Vec::new();

    for name in names {
        if !unique.contains(name) {
            unique.push(name.clone());
        }
    }

    unique
}

fn is_traversal(key: &str, stack: &[Frame]) -> bool {
    let root = key_root(key);
    stack
        .iter()
        .any(|frame| frame.elements.iter().any(|element| element == root))
}

fn key_root(key: &str) -> &str {
    key.split(['.', '[', '(', ':']).next().unwrap_or(key)
}

#[cfg(test)]
mod tests;
