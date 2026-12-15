use super::*;

#[test]
fn heading_levels_follow_the_hash_count() {
    let levels: Vec<usize> = markdown_sections("# A\n## B\n###### C\n")
        .iter()
        .map(|section| section.level)
        .collect();

    assert_eq!(levels, vec![1, 2, 6]);
}

#[test]
fn a_title_keeps_its_code_span_text() {
    let sections = markdown_sections("## Run `bun test` now\n");

    assert_eq!(sections[0].title, "Run bun test now");
}

#[test]
fn code_blocks_cover_fenced_and_indented_code() {
    let content = "text\n\n```\nfenced\n```\n\n    indented\n";
    let ranges = code_block_ranges(content);

    assert_eq!(ranges.len(), 2);
    assert!(content[ranges[0].clone()].contains("fenced"));
    assert!(content[ranges[1].clone()].contains("indented"));
}

#[test]
fn an_indented_block_range_starts_at_its_line() {
    let content = "text\n\n    ## Testing\n";
    let ranges = code_block_ranges(content);

    assert_eq!(
        ranges[0].start,
        content.find("    ##").expect("indented line")
    );
}
