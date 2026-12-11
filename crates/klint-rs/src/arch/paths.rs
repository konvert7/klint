use super::{ArchConfig, StringOrVec};
use crate::files::{match_pattern, relative_path};
use crate::output::Violation;
use schemars::JsonSchema;
use serde::Deserialize;
use std::fs;
use std::path::Path;

const RULE: &str = "arch/paths";

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(
    deny_unknown_fields,
    description = "A path rule. `required` globs must each match at least one existing file or folder; `forbidden` globs must match none. Files git ignores and paths `include` excludes with `!` do not count.",
    extend("examples" = [
        "arch:\n  paths:\n    - required: \"src/lib/auth.ts\"\n      message: \"Auth lives in one place\"\n    - forbidden: [\"src/legacy/**\", \"**/*.orig\"]\n      message: \"Delete it instead of keeping it around\""
    ])
)]
pub(super) struct ArchPathRule {
    #[schemars(
        description = "Glob(s) that must each match at least one existing file or folder. A missing one is reported at its line in the config."
    )]
    required: Option<StringOrVec>,
    #[schemars(
        description = "Glob(s) no existing file or folder may match. Each match is reported once: a forbidden folder is reported, not everything inside it. An entry starting with `!` excludes the paths it matches."
    )]
    forbidden: Option<StringOrVec>,
    #[schemars(description = "Message shown when the rule is broken.")]
    message: String,
    #[schemars(with = "Option<super::schema_shapes::ArchSeverity>")]
    severity: Option<String>,
}

impl ArchConfig {
    pub(crate) fn has_path_rules(&self) -> bool {
        self.paths.as_ref().is_some_and(|rules| !rules.is_empty())
    }

    pub(crate) fn path_violations(
        &self,
        root: &Path,
        paths: &[String],
        config_path: &Path,
    ) -> Vec<Violation> {
        path_violations(
            self.paths.as_deref().unwrap_or_default(),
            root,
            paths,
            config_path,
        )
    }
}

fn path_violations(
    rules: &[ArchPathRule],
    root: &Path,
    paths: &[String],
    config_path: &Path,
) -> Vec<Violation> {
    let config_text = fs::read_to_string(config_path).unwrap_or_default();
    let config_file = relative_path(root, config_path);

    rules
        .iter()
        .flat_map(|rule| {
            let missing = rule
                .missing(paths)
                .map(|glob| rule.violation(&config_file, line_of(&config_text, &glob)));
            let present = rule
                .present(paths)
                .into_iter()
                .map(|path| rule.violation(path, 1));
            missing.chain(present).collect::<Vec<_>>()
        })
        .collect()
}

impl ArchPathRule {
    pub(super) fn globs(&self) -> Vec<String> {
        [&self.required, &self.forbidden]
            .into_iter()
            .flat_map(|items| globs(items.as_ref()))
            .collect()
    }

    fn missing<'r>(&'r self, paths: &'r [String]) -> impl Iterator<Item = String> + 'r {
        globs(self.required.as_ref())
            .into_iter()
            .filter(|glob| !glob.starts_with('!'))
            .filter(|glob| !paths.iter().any(|path| match_pattern(path, glob)))
    }

    fn present<'p>(&self, paths: &'p [String]) -> Vec<&'p String> {
        let globs = globs(self.forbidden.as_ref());
        let (excludes, includes): (Vec<String>, Vec<String>) =
            globs.into_iter().partition(|glob| glob.starts_with('!'));
        let forbids = |path: &str| {
            includes.iter().any(|glob| match_pattern(path, glob))
                && !excludes.iter().any(|glob| match_pattern(path, &glob[1..]))
        };
        let mut reported: Vec<&String> = Vec::new();

        for path in paths {
            let inside_reported = reported
                .iter()
                .any(|parent| path.starts_with(&format!("{parent}/")));

            if !inside_reported && forbids(path) {
                reported.push(path);
            }
        }

        reported
    }

    fn violation(&self, file: &str, line: usize) -> Violation {
        Violation {
            file: file.to_string(),
            line,
            rule: RULE.to_string(),
            message: self.message.clone(),
            severity: self.severity.clone().unwrap_or_else(|| "error".to_string()),
            fix: None,
            span: None,
        }
    }
}

fn globs(items: Option<&StringOrVec>) -> Vec<String> {
    items.map(StringOrVec::items).unwrap_or_default()
}

/// The config line that names this glob: the first line after `arch:` with
/// the glob not negated by a leading `!`.
pub(super) fn line_of(text: &str, glob: &str) -> usize {
    let arch_start = text
        .lines()
        .position(|line| line.starts_with("arch:"))
        .unwrap_or(0);

    text.lines()
        .enumerate()
        .skip(arch_start)
        .find(|(_, line)| names_glob(line, glob))
        .map_or(1, |(index, _)| index + 1)
}

fn names_glob(line: &str, glob: &str) -> bool {
    line.match_indices(glob)
        .any(|(at, _)| !line[..at].ends_with('!'))
}
