use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::ops::Range;
use std::path::Path;

/// A heading and the text it owns: up to the next heading of the same or a
/// higher level, subsections included, trailing blank lines left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MarkdownSection {
    pub level: usize,
    pub title: String,
    pub heading: Range<usize>,
    pub text: Range<usize>,
}

struct Heading {
    level: usize,
    title: String,
    bytes: Range<usize>,
}

pub(crate) fn is_markdown_path(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|ext| ext.to_str()),
        Some("md" | "markdown")
    )
}

/// The byte ranges of fenced and indented code blocks, each widened to the
/// start of its first line: an indented block's own range starts after the
/// indent.
pub(crate) fn code_block_ranges(content: &str) -> Vec<Range<usize>> {
    events(content)
        .filter(|(event, _)| matches!(event, Event::Start(Tag::CodeBlock(_))))
        .map(|(_, bytes)| line_start(content, bytes.start)..bytes.end)
        .collect()
}

fn line_start(content: &str, offset: usize) -> usize {
    content[..offset]
        .rfind('\n')
        .map_or(0, |newline| newline + 1)
}

/// Sections start only at document-level headings: a heading inside a block
/// quote or a list item belongs to the section around it.
pub(crate) fn markdown_sections(content: &str) -> Vec<MarkdownSection> {
    let headings = top_level_headings(content);

    headings
        .iter()
        .enumerate()
        .map(|(index, heading)| {
            let end = headings[index + 1..]
                .iter()
                .find(|next| next.level <= heading.level)
                .map_or(content.len(), |next| next.bytes.start);
            let owned = content[heading.bytes.start..end].trim_end();
            MarkdownSection {
                level: heading.level,
                title: heading.title.clone(),
                heading: heading.bytes.clone(),
                text: heading.bytes.start..heading.bytes.start + owned.len(),
            }
        })
        .collect()
}

fn top_level_headings(content: &str) -> Vec<Heading> {
    let mut headings: Vec<Heading> = Vec::new();
    let mut containers = 0usize;
    let mut open: Option<Heading> = None;

    for (event, bytes) in events(content) {
        match event {
            Event::Start(Tag::BlockQuote(_) | Tag::Item | Tag::FootnoteDefinition(_)) => {
                containers += 1;
            }
            Event::End(TagEnd::BlockQuote(_) | TagEnd::Item | TagEnd::FootnoteDefinition) => {
                containers -= 1;
            }
            Event::Start(Tag::Heading { level, .. }) if containers == 0 => {
                open = Some(Heading {
                    level: heading_level(level),
                    title: String::new(),
                    bytes,
                });
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some(heading) = open.as_mut() {
                    heading.title.push_str(&text);
                }
            }
            Event::End(TagEnd::Heading(_)) => headings.extend(open.take()),
            _ => {}
        }
    }

    headings
}

fn heading_level(level: HeadingLevel) -> usize {
    level as usize
}

fn events(content: &str) -> impl Iterator<Item = (Event<'_>, Range<usize>)> {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_YAML_STYLE_METADATA_BLOCKS);
    Parser::new_ext(content, options).into_offset_iter()
}

#[cfg(test)]
mod tests;
