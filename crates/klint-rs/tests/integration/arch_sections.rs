use crate::arch_markdown::{Finding, findings, found};

const RULE: &str = "arch/section-length";

fn sections(name: &str, rule: &str, doc: &str) -> Vec<Finding> {
    let arch = format!("  sectionLength:\n    - {{{rule}, in: \"AGENTS.md\"}}\n");
    findings(name, &arch, &[("AGENTS.md", doc)])
}

fn section(heading: &str, body_lines: usize) -> String {
    let body: String = (1..=body_lines).map(|n| format!("line {n}\n")).collect();
    format!("{heading}\n{body}\n")
}

#[test]
fn a_section_at_the_maximum_passes_and_one_line_over_is_reported() {
    let doc = format!("{}{}", section("## At", 2), section("## Over", 3));

    assert_eq!(
        sections("sec-max", "lines: {max: 3}", &doc),
        vec![found("AGENTS.md", 5, Some(1), RULE)]
    );
}

#[test]
fn a_section_at_the_minimum_passes_and_one_line_under_is_reported() {
    let doc = format!("{}{}", section("## At", 2), section("## Under", 1));

    assert_eq!(
        sections("sec-min", "lines: {min: 3}", &doc),
        vec![found("AGENTS.md", 5, Some(1), RULE)]
    );
}

#[test]
fn trailing_blank_lines_do_not_count() {
    let doc = "## A\nline\n\n\n\n## B\nline\n";

    assert_eq!(sections("sec-blank", "lines: {max: 2}", doc), vec![]);
}

#[test]
fn characters_have_their_own_window() {
    let doc = "## S\nab\n\n## Long\nabcdefghijklmnopqrstuvwxyz\n";

    assert_eq!(
        sections("sec-chars", "chars: {min: 10, max: 30}", doc),
        vec![
            found("AGENTS.md", 1, Some(1), RULE),
            found("AGENTS.md", 4, Some(1), RULE),
        ]
    );
}

#[test]
fn characters_are_counted_not_bytes() {
    let doc = "## É\néééé\n";

    assert_eq!(sections("sec-utf8", "chars: {max: 9}", doc), vec![]);
}

#[test]
fn subsections_count_toward_their_parent() {
    let doc = "## Parent\n### Child\nline\nline\n## Next\nline\n";

    assert_eq!(
        sections("sec-nested", "lines: {max: 3}", doc),
        vec![found("AGENTS.md", 1, Some(1), RULE)]
    );
}

#[test]
fn level_limits_the_rule_to_headings_of_that_level() {
    let doc = "# Title\nline\nline\nline\n## Part\nline\n";

    assert_eq!(
        sections("sec-level", "level: 2, lines: {max: 1}", doc),
        vec![found("AGENTS.md", 5, Some(1), RULE)]
    );
}

#[test]
fn a_heading_inside_a_code_fence_does_not_start_a_section() {
    let doc = "## Real\n```md\n## Fake\n```\n";

    assert_eq!(
        sections("sec-fence", "lines: {max: 3}", doc),
        vec![found("AGENTS.md", 1, Some(1), RULE)]
    );
}

#[test]
fn a_heading_in_a_quote_or_list_does_not_start_a_section() {
    let doc = "## Real\n> ## Quoted\n- ## Listed\n";

    assert_eq!(sections("sec-nested-block", "lines: {min: 3}", doc), vec![]);
}

#[test]
fn a_setext_heading_starts_a_section_and_frontmatter_does_not() {
    let doc = "---\ntitle: x\n---\nIntro\n\nPart\n----\nline\nline\n";

    assert_eq!(
        sections("sec-setext", "lines: {max: 3}", doc),
        vec![found("AGENTS.md", 6, Some(1), RULE)]
    );
}

#[test]
fn the_message_names_the_measure_and_the_bound() {
    let arch = "  sectionLength:\n    - {lines: {max: 1}, in: \"AGENTS.md\"}\n";
    let project = crate::common::temp_root("sec-message");
    std::fs::create_dir_all(&project).expect("create dir");
    std::fs::write(project.join("AGENTS.md"), "## Setup\nline\n").expect("write doc");
    std::fs::write(
        project.join("klint.yaml"),
        format!("include: [\".\"]\nrules: {{}}\narch:\n{arch}"),
    )
    .expect("write config");
    let output = klint_rs::run(klint_rs::RunOptions {
        config_dir: project.clone(),
    })
    .expect("valid config runs");
    let _ = std::fs::remove_dir_all(&project);

    let messages: Vec<String> = output
        .violations
        .into_iter()
        .filter(|violation| violation.rule == RULE)
        .map(|violation| violation.message)
        .collect();
    assert_eq!(
        messages,
        vec!["Section \"Setup\" has 2 lines, over the maximum of 1.".to_string()]
    );
}

#[test]
fn carriage_returns_are_not_characters() {
    let doc = "## A\r\nabc\r\n";

    assert_eq!(sections("sec-crlf", "chars: {min: 8, max: 8}", doc), vec![]);
}

#[test]
fn a_heading_after_a_quote_or_list_starts_a_section_again() {
    let doc = "## A\n> quote\n\n- item\n\n## B\nline\nline\nline\n";

    assert_eq!(
        sections("sec-after-quote", "level: 2, lines: {max: 3}", doc),
        vec![
            found("AGENTS.md", 1, Some(1), RULE),
            found("AGENTS.md", 6, Some(1), RULE),
        ]
    );
}

#[test]
fn only_markdown_files_in_scope_are_checked() {
    let arch = "  sectionLength:\n    - {lines: {max: 1}, in: [\"docs/*.md\", \"docs/*.txt\"]}\n";
    let long = "## A\nline\n";

    assert_eq!(
        findings(
            "sec-scope",
            arch,
            &[
                ("docs/a.md", long),
                ("docs/notes.txt", long),
                ("other/b.md", long),
            ]
        ),
        vec![found("docs/a.md", 1, Some(1), RULE)]
    );
}

#[test]
fn html_comments_do_not_count_toward_a_section() {
    let doc = "## Empty\n\n<!--\nWhat a caller sees.\nNot a file list.\n-->\n\n## Filled\n\n<!-- guidance -->\nNone: internal change only.\n";

    assert_eq!(
        sections("sec-comments", "lines: {min: 3}", doc),
        vec![found("AGENTS.md", 1, Some(1), RULE)]
    );
}

#[test]
fn an_inline_html_comment_has_no_characters() {
    let doc = "## A\nab <!-- a long inline note --> cd\n";

    assert_eq!(
        sections("sec-inline-comment", "chars: {max: 12}", doc),
        vec![]
    );
}

#[test]
fn a_size_of_one_reads_in_the_singular() {
    let arch = "  sectionLength:\n    - {lines: {min: 2}, in: \"AGENTS.md\"}\n";
    let project = crate::common::temp_root("sec-singular");
    std::fs::create_dir_all(&project).expect("create dir");
    std::fs::write(project.join("AGENTS.md"), "## Setup\n").expect("write doc");
    std::fs::write(
        project.join("klint.yaml"),
        format!("include: [\".\"]\nrules: {{}}\narch:\n{arch}"),
    )
    .expect("write config");
    let output = klint_rs::run(klint_rs::RunOptions {
        config_dir: project.clone(),
    })
    .expect("valid config runs");
    let _ = std::fs::remove_dir_all(&project);

    let messages: Vec<String> = output
        .violations
        .into_iter()
        .map(|violation| violation.message)
        .collect();
    assert_eq!(
        messages,
        vec!["Section \"Setup\" has 1 line, below the minimum of 2.".to_string()]
    );
}

#[test]
fn html_that_is_not_a_comment_still_counts() {
    let block = "## Block\n\n<details>\n<summary>More</summary>\n</details>\n";
    let inline = "## Inline\nPress <kbd>Ctrl</kbd> now\n";

    assert_eq!(
        sections("sec-html-block", "lines: {max: 3}", block),
        vec![found("AGENTS.md", 1, Some(1), RULE)]
    );
    assert_eq!(
        sections("sec-html-inline", "chars: {max: 30}", inline),
        vec![found("AGENTS.md", 1, Some(1), RULE)]
    );
}
