use super::paths::line_of;
use super::{ArchConfig, StringOrVec};
use crate::files::{excluded_by, is_git_ignored, relative_path};
use crate::output::Violation;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const RULE: &str = "klint/contradiction";

/// The settings a rule's scope can contradict.
pub(crate) struct Reach<'a> {
    pub root: &'a Path,
    pub include: &'a [String],
    pub respect_gitignore: bool,
}

impl ArchConfig {
    /// One warning per glob whose files exist but that the settings never let
    /// a rule see: git-ignored, excluded by `include`, or outside it.
    pub(crate) fn contradictions(&self, reach: &Reach<'_>, config_path: &Path) -> Vec<Violation> {
        let config_text = fs::read_to_string(config_path).unwrap_or_default();
        let config_file = relative_path(reach.root, config_path);
        let scopes = self.scope_globs().into_iter().map(|glob| (glob, true));
        let paths = self.path_globs().into_iter().map(|glob| (glob, false));

        scopes
            .chain(paths)
            .filter_map(|(glob, linted)| {
                let reason = reach.blocks(&glob, linted)?;
                Some(Violation {
                    file: config_file.clone(),
                    line: line_of(&config_text, &glob),
                    rule: RULE.to_string(),
                    message: format!("\"{glob}\" never applies: {reason}"),
                    severity: "warn".to_string(),
                    fix: None,
                    span: None,
                })
            })
            .collect()
    }

    fn scope_globs(&self) -> BTreeSet<String> {
        let forbidden = self.forbidden.iter().flatten().map(|rule| &rule.in_scope);
        let singleton = self
            .singleton
            .iter()
            .flatten()
            .filter_map(|rule| rule.in_scope.as_ref());
        let required = self.required.iter().flatten().map(|rule| &rule.in_scope);
        let max_lines = self.max_lines.iter().flatten().map(|rule| &rule.in_scope);
        let density = self
            .max_comment_density
            .iter()
            .flatten()
            .map(|rule| &rule.in_scope);
        let block = self
            .max_comment_block
            .iter()
            .flatten()
            .map(|rule| &rule.in_scope);

        forbidden
            .chain(singleton)
            .chain(required)
            .chain(max_lines)
            .chain(density)
            .chain(block)
            .flat_map(|scope| self.layer_globs(scope))
            .filter(|glob| !glob.starts_with('!'))
            .collect()
    }

    fn layer_globs(&self, scope: &StringOrVec) -> Vec<String> {
        scope
            .items()
            .into_iter()
            .flat_map(|item| {
                self.layers
                    .as_ref()
                    .and_then(|layers| layers.get(&item))
                    .cloned()
                    .unwrap_or_else(|| vec![item])
            })
            .collect()
    }

    fn path_globs(&self) -> BTreeSet<String> {
        self.paths
            .iter()
            .flatten()
            .flat_map(|rule| rule.globs())
            .filter(|glob| !glob.starts_with('!'))
            .collect()
    }
}

impl Reach<'_> {
    fn blocks(&self, glob: &str, linted: bool) -> Option<String> {
        let base = literal_base(glob);

        if base.is_empty() || !self.root.join(&base).exists() {
            return None;
        }

        if self.respect_gitignore && is_git_ignored(self.root, &base) {
            return Some(format!(
                "{base} is git-ignored. Remove the rule, or set respectGitignore: false."
            ));
        }

        if let Some(pattern) = excluded_by(self.include, &base) {
            return Some(format!("{base} is excluded by \"!{pattern}\" in include."));
        }

        (linted && self.outside_include(&base))
            .then(|| format!("{base} is outside include, so nothing there is linted."))
    }

    fn outside_include(&self, base: &str) -> bool {
        !self
            .include
            .iter()
            .filter(|pattern| !pattern.starts_with('!'))
            .map(|pattern| literal_base(pattern))
            .any(|include| nested(base, &include) || nested(&include, base))
    }
}

/// The path segments before the first wildcard, e.g. `src/lib` for `src/lib/**/*.ts`.
fn literal_base(glob: &str) -> String {
    glob.trim_start_matches("./")
        .split('/')
        .take_while(|segment| !segment.contains(['*', '?', '[', '{']))
        .filter(|segment| !segment.is_empty() && *segment != ".")
        .collect::<Vec<_>>()
        .join("/")
}

fn nested(path: &str, ancestor: &str) -> bool {
    ancestor.is_empty() || path == ancestor || path.starts_with(&format!("{ancestor}/"))
}
