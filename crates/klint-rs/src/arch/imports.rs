use super::layers::{in_prefixes, resolve_layer_mask, resolve_layer_prefixes};
use super::resolve::{ResolveContext, resolve_import};
use super::*;
use crate::files::{
    is_cpp_source, is_csharp_source, is_javascript_like_source, is_python_source, is_rust_source,
    is_swift_source, relative_path, supports_import_scan,
};
use crate::output::{Span, Violation};
use crate::syntax::scan_imports_from_tree;
use std::ops::Range;
use std::path::{Path, PathBuf};
use tree_sitter::Node;

pub(super) struct ImportPass {
    scope: Vec<bool>,
    allow_type_only: bool,
    deny_packages: Vec<String>,
    deny_prefixes: Option<Vec<PathBuf>>,
    allow_prefixes: Option<Vec<PathBuf>>,
    message: Option<String>,
    severity: String,
}

pub(super) fn plan_import_passes(
    arch: &ArchConfig,
    files: &[PathBuf],
    root: &Path,
) -> Vec<ImportPass> {
    let Some(rules) = &arch.imports else {
        return Vec::new();
    };

    rules
        .iter()
        .filter(|rule| rule.deny.is_some() || rule.allow.is_some() || rule.deny_packages.is_some())
        .map(|rule| ImportPass {
            scope: resolve_layer_mask(&rule.from, arch.layers.as_ref(), root, files),
            allow_type_only: rule.type_only.as_deref() == Some("allow"),
            deny_packages: rule
                .deny_packages
                .as_ref()
                .map(StringOrVec::items)
                .unwrap_or_default(),
            deny_prefixes: rule
                .deny
                .as_ref()
                .map(|deny| resolve_layer_prefixes(deny, arch.layers.as_ref(), root)),
            allow_prefixes: rule
                .allow
                .as_ref()
                .map(|allow| resolve_layer_prefixes(allow, arch.layers.as_ref(), root)),
            message: rule.message.clone(),
            severity: rule.severity.as_deref().unwrap_or("error").to_string(),
        })
        .collect()
}

impl ImportPass {
    pub(super) fn covers(&self, file_index: usize, file: &Path) -> bool {
        self.scope.get(file_index).copied().unwrap_or(false) && supports_import_scan(file)
    }

    pub(super) fn scan(
        &self,
        file: &Path,
        root: &Path,
        node: Node<'_>,
        source: &[u8],
        context: &ResolveContext,
    ) -> Vec<Violation> {
        scan_imports_from_tree(file, node, source)
            .into_iter()
            .filter(|import| !(self.allow_type_only && import.is_type_only))
            .filter_map(|import| {
                let message = self.import_message(file, root, &import.specifier, context)?;
                let span = span_on_line(source, import.bytes, import.line);
                Some(self.violation(file, root, import.line, span, message))
            })
            .collect()
    }

    fn import_message(
        &self,
        file: &Path,
        root: &Path,
        specifier: &str,
        context: &ResolveContext,
    ) -> Option<&'static str> {
        let resolved = resolve_import(file, root, specifier, context);

        if (resolved.is_none() || names_package_by_path(file))
            && denies_package(file, specifier, &self.deny_packages)
        {
            return Some("Import of a denied package");
        }

        self.boundary_message(&resolved?)
    }

    fn boundary_message(&self, resolved: &Path) -> Option<&'static str> {
        if let Some(prefixes) = &self.deny_prefixes {
            return in_prefixes(resolved, prefixes).then_some("Import crosses a denied boundary");
        }

        let prefixes = self.allow_prefixes.as_ref()?;
        (!in_prefixes(resolved, prefixes)).then_some("Import is not in the allowed list")
    }

    fn violation(
        &self,
        file: &Path,
        root: &Path,
        line: usize,
        span: Option<Span>,
        fallback: &str,
    ) -> Violation {
        Violation {
            file: relative_path(root, file),
            line,
            rule: "arch/imports".to_string(),
            message: self.message.as_deref().unwrap_or(fallback).to_string(),
            severity: self.severity.clone(),
            fix: None,
            span,
        }
    }
}

/// The specifier's span, when it starts on the line the violation names; a
/// multi-line `use` list reports its declaration line, so a later branch has
/// no column there.
fn span_on_line(source: &[u8], bytes: Range<usize>, line: usize) -> Option<Span> {
    let content = std::str::from_utf8(source).ok()?;
    let row = content.get(..bytes.start)?.matches('\n').count() + 1;

    (row == line)
        .then(|| Span::within(content, bytes))
        .flatten()
}

fn denies_package(file: &Path, specifier: &str, entries: &[String]) -> bool {
    package_separator(file)
        .is_some_and(|separator| matches_package(package_path(file, specifier), entries, separator))
}

/// A C++ include names its library by path even when an include directory
/// resolves it to a vendored copy, so `deny-packages` applies either way.
/// Elsewhere a specifier that resolves to a project file is not a package.
fn names_package_by_path(file: &Path) -> bool {
    is_cpp_source(file)
}

/// The package path a specifier names. A C++ system include is recorded with
/// its angle brackets, which are delimiters rather than part of the path.
fn package_path<'a>(file: &Path, specifier: &'a str) -> &'a str {
    if is_cpp_source(file) {
        specifier.trim_start_matches('<').trim_end_matches('>')
    } else {
        specifier
    }
}

/// What splits a package specifier into segments — `/` for npm specifiers,
/// `.` for Python modules, so `next` covers `next/headers` and `os` covers
/// `os.path`. Languages without package-level imports yield nothing.
fn package_separator(file: &Path) -> Option<&'static str> {
    if is_javascript_like_source(file) || is_cpp_source(file) {
        Some("/")
    } else if is_python_source(file) || is_swift_source(file) || is_csharp_source(file) {
        Some(".")
    } else if is_rust_source(file) {
        Some("::")
    } else {
        None
    }
}

fn matches_package(specifier: &str, entries: &[String], separator: &str) -> bool {
    entries
        .iter()
        .any(|entry| specifier == entry || specifier.starts_with(&format!("{entry}{separator}")))
}

#[cfg(test)]
mod tests {
    use super::{matches_package, package_separator, span_on_line};
    use std::path::Path;

    #[test]
    fn a_specifier_on_the_reported_line_gets_a_span() {
        let source = b"use a::{\n    b,\n};\n";
        let span = span_on_line(source, 6..7, 1).expect("span on line 1");

        assert_eq!((span.column, span.width), (7, 1));
    }

    #[test]
    fn a_specifier_below_the_reported_line_gets_none() {
        let source = b"use a::{\n    b,\n};\n";

        assert!(span_on_line(source, 13..14, 1).is_none());
    }

    #[test]
    fn matches_npm_packages_by_slash_segment() {
        let entries = vec!["next".to_string(), "node:fs".to_string()];
        assert!(matches_package("next", &entries, "/"));
        assert!(matches_package("next/headers", &entries, "/"));
        assert!(matches_package("node:fs/promises", &entries, "/"));
        assert!(!matches_package("nextra", &entries, "/"));
    }

    #[test]
    fn matches_python_modules_by_dot_segment() {
        let entries = vec!["os".to_string(), "google.cloud".to_string()];
        assert!(matches_package("os", &entries, "."));
        assert!(matches_package("os.path", &entries, "."));
        assert!(matches_package("google.cloud.storage", &entries, "."));
        assert!(!matches_package("oscrypto", &entries, "."));
        assert!(!matches_package("google.protobuf", &entries, "."));
    }

    #[test]
    fn separates_swift_specifiers_by_dot() {
        assert_eq!(
            package_separator(Path::new("Sources/App/Core/Auth.swift")),
            Some(".")
        );
        let entries = vec!["UIKit".to_string()];
        assert!(matches_package("UIKit", &entries, "."));
        assert!(!matches_package("UIKitten", &entries, "."));
    }
}
