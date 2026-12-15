use super::layers::resolve_text_mask;
use super::schema_shapes::ArchSeverity;
use super::{ArchConfig, StringOrVec};
use crate::files::relative_path;
use crate::output::{Span, Violation};
use crate::syntax::{MarkdownSection, is_markdown_path, markdown_sections};
use schemars::JsonSchema;
use serde::Deserialize;
use std::path::{Path, PathBuf};

const RULE: &str = "arch/section-length";

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(
    deny_unknown_fields,
    extend("anyOf" = [{"required": ["lines"]}, {"required": ["chars"]}]),
    description = "A size window for Markdown sections. A section is a heading and everything up to the next heading of the same or a higher level, subsections included; HTML comments and trailing blank lines do not count. Headings inside code fences, block quotes and list items do not start a section, and text before the first heading is not one.",
    extend("examples" = [
        "arch:\n  sectionLength:\n    - level: 2\n      lines: {min: 3, max: 40}\n      chars: {max: 2500}\n      in: \"**/AGENTS.md\"\n      message: \"Keep AGENTS.md sections short but not empty\""
    ])
)]
pub(super) struct ArchSectionLengthRule {
    #[schemars(
        range(min = 1, max = 6),
        description = "Heading level the window applies to (1 for `#`, 2 for `##`, and so on). Omitted, every level is checked."
    )]
    level: Option<usize>,
    #[schemars(
        description = "Line window: the heading line through the section's last non-blank line."
    )]
    lines: Option<Window>,
    #[schemars(
        description = "Character window over the same text the line count covers, counted in characters, not bytes."
    )]
    chars: Option<Window>,
    #[serde(rename = "in")]
    #[schemars(
        description = "Layer name(s) or glob(s) naming the Markdown files to check. Other files are not checked."
    )]
    in_scope: StringOrVec,
    #[schemars(
        description = "Optional error message. Defaults to one naming the section, its size and the bound it breaks."
    )]
    message: Option<String>,
    #[schemars(with = "Option<ArchSeverity>")]
    severity: Option<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[schemars(
    deny_unknown_fields,
    extend("minProperties" = 1),
    description = "Inclusive bounds; give at least one. A size equal to `min` or `max` passes."
)]
struct Window {
    #[schemars(range(min = 1), description = "Smallest size allowed.")]
    min: Option<usize>,
    #[schemars(range(min = 1), description = "Largest size allowed.")]
    max: Option<usize>,
}

impl ArchConfig {
    pub(super) fn section_scopes(&self) -> impl Iterator<Item = &StringOrVec> {
        self.section_length
            .iter()
            .flatten()
            .map(|rule| &rule.in_scope)
    }
}

pub(super) struct SectionPass {
    level: Option<usize>,
    lines: Option<Window>,
    chars: Option<Window>,
    scope: Vec<bool>,
    message: Option<String>,
    severity: String,
}

pub(super) fn plan_section_passes(
    arch: &ArchConfig,
    files: &[PathBuf],
    root: &Path,
) -> Vec<SectionPass> {
    arch.section_length
        .iter()
        .flatten()
        .map(|rule| SectionPass {
            level: rule.level,
            lines: rule.lines,
            chars: rule.chars,
            scope: resolve_text_mask(&rule.in_scope, arch.layers.as_ref(), root, files),
            message: rule.message.clone(),
            severity: rule.severity.as_deref().unwrap_or("error").to_string(),
        })
        .collect()
}

struct Measure {
    one: &'static str,
    many: &'static str,
}

impl Measure {
    const LINES: Self = Self {
        one: "line",
        many: "lines",
    };
    const CHARS: Self = Self {
        one: "character",
        many: "characters",
    };

    fn of(&self, size: usize) -> String {
        format!("{size} {}", if size == 1 { self.one } else { self.many })
    }
}

struct Breach {
    size: String,
    side: &'static str,
    bound: usize,
}

impl SectionPass {
    pub(super) fn covers(&self, file_index: usize, file: &Path) -> bool {
        self.scope.get(file_index).copied().unwrap_or(false) && is_markdown_path(file)
    }

    pub(super) fn scan(&self, file: &Path, root: &Path, content: &str) -> Vec<Violation> {
        markdown_sections(content)
            .into_iter()
            .filter(|section| self.level.is_none_or(|level| level == section.level))
            .filter_map(|section| {
                let breach = self.breach(&section)?;
                Some(self.violation(file, root, content, &section, &breach))
            })
            .collect()
    }

    fn breach(&self, section: &MarkdownSection) -> Option<Breach> {
        let text = section.prose.as_str();
        let lines = text.lines().count();
        let chars = text.chars().filter(|&character| character != '\r').count();

        outside(self.lines, lines, Measure::LINES)
            .or_else(|| outside(self.chars, chars, Measure::CHARS))
    }

    fn violation(
        &self,
        file: &Path,
        root: &Path,
        content: &str,
        section: &MarkdownSection,
        breach: &Breach,
    ) -> Violation {
        let default = format!(
            "Section \"{}\" has {}, {} the {} of {}.",
            section.title,
            breach.size,
            if breach.side == "minimum" {
                "below"
            } else {
                "over"
            },
            breach.side,
            breach.bound
        );
        Violation {
            file: relative_path(root, file),
            line: content[..section.heading.start].matches('\n').count() + 1,
            rule: RULE.to_string(),
            message: self.message.clone().unwrap_or(default),
            severity: self.severity.clone(),
            fix: None,
            span: Span::within(content, section.heading.clone()),
        }
    }
}

fn outside(window: Option<Window>, size: usize, measure: Measure) -> Option<Breach> {
    let window = window?;
    let breach = |side, bound| Breach {
        size: measure.of(size),
        side,
        bound,
    };

    match (window.min, window.max) {
        (Some(min), _) if size < min => Some(breach("minimum", min)),
        (_, Some(max)) if size > max => Some(breach("maximum", max)),
        _ => None,
    }
}
