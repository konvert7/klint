use super::ArchConfig;
use super::layers::resolve_text_mask;
use crate::files::relative_path;
use crate::output::Violation;
use std::path::{Path, PathBuf};

pub(super) struct MaxLinesPass {
    limit: usize,
    scope: Vec<bool>,
    message: Option<String>,
    severity: String,
}

pub(super) fn plan_max_lines_passes(
    arch: &ArchConfig,
    files: &[PathBuf],
    root: &Path,
) -> Vec<MaxLinesPass> {
    let Some(rules) = &arch.max_lines else {
        return Vec::new();
    };
    rules
        .iter()
        .map(|rule| MaxLinesPass {
            limit: rule.limit,
            scope: resolve_text_mask(&rule.in_scope, arch.layers.as_ref(), root, files),
            message: rule.message.clone(),
            severity: rule.severity.as_deref().unwrap_or("error").to_string(),
        })
        .collect()
}

impl MaxLinesPass {
    pub(super) fn scan(
        &self,
        file_index: usize,
        file: &Path,
        root: &Path,
        content: &str,
    ) -> Vec<Violation> {
        if !self.scope.get(file_index).copied().unwrap_or(false) {
            return Vec::new();
        }

        if content.lines().count() <= self.limit {
            return Vec::new();
        }

        vec![Violation {
            file: relative_path(root, file),
            line: self.limit + 1,
            rule: "arch/max-lines".to_string(),
            message: self
                .message
                .clone()
                .unwrap_or_else(|| format!("File exceeds the maximum of {} lines", self.limit)),
            severity: self.severity.clone(),
            fix: None,
            span: None,
        }]
    }
}
