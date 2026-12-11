use super::layers::resolve_text_mask;
use super::patterns::LineMatcher;
use super::{ArchConfig, StringOrVec};
use crate::files::relative_path;
use crate::output::{Span, Violation};
use crate::syntax::{ConfigEntry, is_config_path, path_matches, path_starts_with};
use std::mem::take;
use std::path::{Path, PathBuf};

enum Check {
    Forbidden,
    Required,
}

struct KeySpec {
    include: Vec<Vec<String>>,
    exclude: Vec<Vec<String>>,
}

struct Selector<'s> {
    field: &'s str,
    value: &'s str,
}

impl<'s> Selector<'s> {
    fn parse(segment: &'s str) -> Option<Self> {
        let (field, value) = segment
            .strip_prefix('[')?
            .strip_suffix(']')?
            .split_once('=')?;
        Some(Self { field, value })
    }

    fn picks(&self, entry: &ConfigEntry) -> bool {
        entry.path.last().is_some_and(|last| last == self.field)
            && entry.value.as_deref() == Some(self.value)
    }
}

fn split_key(key: &str) -> Vec<String> {
    let mut segments = Vec::new();
    let mut segment = String::new();
    let mut in_selector = false;

    for character in key.chars() {
        match character {
            '.' if !in_selector => segments.push(take(&mut segment)),
            '[' if !in_selector => {
                if !segment.is_empty() {
                    segments.push(take(&mut segment));
                }

                in_selector = true;
                segment.push(character);
            }
            ']' => {
                in_selector = false;
                segment.push(character);
            }
            _ => segment.push(character),
        }
    }

    segments.push(segment);
    segments
}

fn resolve(pattern: &[String], entries: &[ConfigEntry]) -> Vec<Vec<String>> {
    let Some((at, selector)) = pattern
        .iter()
        .enumerate()
        .find_map(|(at, segment)| Some((at, Selector::parse(segment)?)))
    else {
        return vec![pattern.to_vec()];
    };
    let parent = &pattern[..at];
    let rest = &pattern[at + 1..];

    entries
        .iter()
        .filter(|entry| selector.picks(entry) && entry.path.len() >= 2)
        .map(|entry| &entry.path[..entry.path.len() - 1])
        .filter(|item| path_matches(parent, &item[..item.len() - 1]))
        .flat_map(|item| resolve(&[item, rest].concat(), entries))
        .collect()
}

impl KeySpec {
    fn parse(items: &StringOrVec) -> Self {
        let items = items.items();

        Self {
            include: items
                .iter()
                .filter(|key| !key.starts_with('!'))
                .map(|key| split_key(key))
                .collect(),
            exclude: items
                .iter()
                .filter_map(|key| key.strip_prefix('!'))
                .map(split_key)
                .collect(),
        }
    }

    fn selects(&self, path: &[String]) -> bool {
        self.include.iter().any(|key| path_matches(key, path))
            && !self.exclude.iter().any(|key| path_matches(key, path))
    }

    fn is_parent_of(&self, path: &[String]) -> bool {
        self.include.iter().any(|key| path_starts_with(path, key))
    }

    fn has_wildcard(&self) -> bool {
        self.include
            .iter()
            .flatten()
            .filter(|segment| Selector::parse(segment).is_none())
            .any(|segment| segment.contains('*'))
    }

    fn resolved(&self, entries: &[ConfigEntry]) -> Self {
        let resolve_all = |patterns: &[Vec<String>]| {
            patterns
                .iter()
                .flat_map(|pattern| resolve(pattern, entries))
                .collect()
        };

        Self {
            include: resolve_all(&self.include),
            exclude: resolve_all(&self.exclude),
        }
    }
}

pub(super) struct KeyPass {
    rule_name: &'static str,
    check: Check,
    scope: Vec<bool>,
    key: KeySpec,
    matcher: Option<LineMatcher>,
    message: String,
    severity: String,
}

struct KeyRule<'r> {
    key: &'r StringOrVec,
    pattern: Option<&'r str>,
    in_scope: &'r StringOrVec,
    message: &'r str,
    severity: Option<&'r str>,
}

pub(super) fn plan_key_passes(arch: &ArchConfig, files: &[PathBuf], root: &Path) -> Vec<KeyPass> {
    let forbidden = arch.forbidden.iter().flatten().filter_map(|rule| {
        let rule_key = KeyRule {
            key: rule.key.as_ref()?,
            pattern: rule.pattern.as_deref(),
            in_scope: &rule.in_scope,
            message: &rule.message,
            severity: rule.severity.as_deref(),
        };
        Some(("arch/forbidden", Check::Forbidden, rule_key))
    });
    let required = arch.required.iter().flatten().filter_map(|rule| {
        let rule_key = KeyRule {
            key: rule.key.as_ref()?,
            pattern: rule.pattern.as_deref(),
            in_scope: &rule.in_scope,
            message: &rule.message,
            severity: rule.severity.as_deref(),
        };
        Some(("arch/required", Check::Required, rule_key))
    });

    forbidden
        .chain(required)
        .map(|(rule_name, check, rule)| KeyPass {
            rule_name,
            check,
            scope: resolve_text_mask(rule.in_scope, arch.layers.as_ref(), root, files),
            key: KeySpec::parse(rule.key),
            matcher: rule.pattern.map(LineMatcher::build),
            message: rule.message.to_string(),
            severity: rule.severity.unwrap_or("error").to_string(),
        })
        .collect()
}

impl KeyPass {
    pub(super) fn covers(&self, file_index: usize, file: &Path) -> bool {
        self.scope.get(file_index).copied().unwrap_or(false) && is_config_path(file)
    }

    pub(super) fn scan(
        &self,
        file: &Path,
        root: &Path,
        content: &str,
        entries: &[ConfigEntry],
    ) -> Vec<Violation> {
        let key = self.key.resolved(entries);
        let found = entries_at(entries, &key, self.key.has_wildcard());
        let Some(flagged) = self.flagged(found) else {
            return vec![self.violation(file, root, 1, None)];
        };

        flagged
            .into_iter()
            .map(|entry| {
                let line = content[..entry.key.start].matches('\n').count() + 1;
                let span = Span::within(content, entry.key.clone());
                self.violation(file, root, line, span)
            })
            .collect()
    }

    fn flagged<'e>(&self, found: Vec<&'e ConfigEntry>) -> Option<Vec<&'e ConfigEntry>> {
        let every_match = self.key.has_wildcard();

        match self.check {
            Check::Forbidden => Some(
                found
                    .into_iter()
                    .filter(|entry| self.value_matches(entry))
                    .collect(),
            ),
            Check::Required if found.is_empty() && !every_match => None,
            Check::Required => Some(
                found
                    .into_iter()
                    .filter(|entry| !(every_match && entry.value.is_none()))
                    .filter(|entry| !self.value_matches(entry))
                    .collect(),
            ),
        }
    }

    fn value_matches(&self, entry: &ConfigEntry) -> bool {
        self.matcher.as_ref().is_none_or(|matcher| {
            entry
                .value
                .as_deref()
                .is_some_and(|value| matcher.matches_value(value))
        })
    }

    fn violation(&self, file: &Path, root: &Path, line: usize, span: Option<Span>) -> Violation {
        Violation {
            file: relative_path(root, file),
            line,
            rule: self.rule_name.to_string(),
            message: self.message.clone(),
            severity: self.severity.clone(),
            fix: None,
            span,
        }
    }
}

fn entries_at<'e>(
    entries: &'e [ConfigEntry],
    key: &KeySpec,
    every_match: bool,
) -> Vec<&'e ConfigEntry> {
    let exact: Vec<&ConfigEntry> = entries
        .iter()
        .filter(|entry| key.selects(&entry.path))
        .collect();

    if !exact.is_empty() || every_match {
        return exact;
    }

    entries
        .iter()
        .find(|entry| key.is_parent_of(&entry.path))
        .into_iter()
        .collect()
}
