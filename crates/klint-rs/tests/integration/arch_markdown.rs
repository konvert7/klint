use crate::common;

use common::temp_root;
use klint_rs::{RunOptions, run};
use std::fs::{create_dir_all, remove_dir_all, write};
use std::path::PathBuf;

struct Project(PathBuf);

impl Drop for Project {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}

pub(crate) type Finding = (String, usize, Option<usize>, String);

pub(crate) fn findings(name: &str, arch: &str, files: &[(&str, &str)]) -> Vec<Finding> {
    let project = Project(temp_root(name));

    for (file, text) in files {
        let path = project.0.join(file);
        create_dir_all(path.parent().expect("parent dir")).expect("create dirs");
        write(path, text).expect("write file");
    }

    write(
        project.0.join("klint.yaml"),
        format!("include: [\".\"]\nrules: {{}}\narch:\n{arch}"),
    )
    .expect("write config");
    let output = run(RunOptions {
        config_dir: project.0.clone(),
    })
    .expect("valid config runs");
    let mut found: Vec<Finding> = output
        .violations
        .into_iter()
        .filter(|violation| violation.file != "klint.yaml")
        .map(|violation| {
            let column = violation.span.map(|span| span.column);
            (violation.file, violation.line, column, violation.rule)
        })
        .collect();
    found.sort();
    found
}

pub(crate) fn found(file: &str, line: usize, column: Option<usize>, rule: &str) -> Finding {
    (file.to_string(), line, column, rule.to_string())
}

const SKILL_KEYS: &str = "  required:\n    - {key: name, in: \"skills/**/SKILL.md\", message: \"Name the skill\"}\n    - {key: status, pattern: \"re:^(draft|published)$\", in: \"skills/**/SKILL.md\", message: \"Set a status\"}\n";

#[test]
fn frontmatter_keys_are_checked_like_a_yaml_file() {
    let good = "---\nname: a\nstatus: draft\n---\n# A\n";
    let wrong = "---\nname: b\nstatus: done\n---\n# B\n";
    let missing = "---\nstatus: draft\n---\n# C\n";

    assert_eq!(
        findings(
            "md-frontmatter",
            SKILL_KEYS,
            &[
                ("skills/a/SKILL.md", good),
                ("skills/b/SKILL.md", wrong),
                ("skills/c/SKILL.md", missing),
            ]
        ),
        vec![
            found("skills/b/SKILL.md", 3, Some(1), "arch/required"),
            found("skills/c/SKILL.md", 1, None, "arch/required"),
        ]
    );
}

#[test]
fn a_file_without_frontmatter_is_missing_every_key() {
    let bare = "# D\nname: not frontmatter\n";

    assert_eq!(
        findings(
            "md-no-frontmatter",
            SKILL_KEYS,
            &[("skills/d/SKILL.md", bare)]
        ),
        vec![
            found("skills/d/SKILL.md", 1, None, "arch/required"),
            found("skills/d/SKILL.md", 1, None, "arch/required"),
        ]
    );
}

#[test]
fn a_forbidden_frontmatter_value_is_reported_at_its_key() {
    let arch =
        "  forbidden:\n    - {key: tags.*, pattern: wip, in: \"docs/*.md\", message: \"No wip\"}\n";
    let doc = "---\ntitle: T\ntags: [api, wip]\n---\nBody wip\n";

    assert_eq!(
        findings("md-forbidden-key", arch, &[("docs/a.md", doc)]),
        vec![found("docs/a.md", 3, Some(13), "arch/forbidden")]
    );
}

const TESTING_SECTION: &str = "  required:\n    - {pattern: \"re:^## Testing$\", in: \"**/AGENTS.md\", message: \"Say how to test\"}\n";

#[test]
fn a_required_pattern_must_appear_on_some_line() {
    let with = "# Agents\n\n## Testing\nRun it.\n";
    let without = "# Agents\n\n### Testing\nRun it.\n";

    assert_eq!(
        findings(
            "md-required-text",
            TESTING_SECTION,
            &[("AGENTS.md", with), ("pkg/AGENTS.md", without)]
        ),
        vec![found("pkg/AGENTS.md", 1, None, "arch/required")]
    );
}

#[test]
fn a_required_pattern_works_in_any_text_file() {
    let arch = "  required:\n    - {pattern: \"SPDX-License-Identifier:\", in: \"src/**/*.ts\", message: \"Add the license header\"}\n";

    assert_eq!(
        findings(
            "md-required-any",
            arch,
            &[
                (
                    "src/a.ts",
                    "// SPDX-License-Identifier: MIT\nexport const a = 1;\n"
                ),
                ("src/b.ts", "export const b = 1;\n"),
            ]
        ),
        vec![found("src/b.ts", 1, None, "arch/required")]
    );
}

#[test]
fn a_required_heading_inside_a_code_fence_does_not_count() {
    let fenced = "# Agents\n\n```md\n## Testing\n```\n";
    let indented = "# Agents\n\n    ## Testing\n";
    let real = "# Agents\n\n```md\n## Testing\n```\n\n## Testing\nRun it.\n";

    assert_eq!(
        findings(
            "md-required-fence",
            TESTING_SECTION,
            &[
                ("a/AGENTS.md", fenced),
                ("b/AGENTS.md", indented),
                ("c/AGENTS.md", real),
            ]
        ),
        vec![
            found("a/AGENTS.md", 1, None, "arch/required"),
            found("b/AGENTS.md", 1, None, "arch/required"),
        ]
    );
}

#[test]
fn a_forbidden_pattern_still_matches_inside_a_code_fence() {
    let arch =
        "  forbidden:\n    - {pattern: \"npm install\", in: \"docs/*.md\", message: \"Use bun\"}\n";
    let doc = "# Setup\n\n```sh\nnpm install\n```\n";

    assert_eq!(
        findings("md-forbidden-fence", arch, &[("docs/a.md", doc)]),
        vec![found("docs/a.md", 4, Some(1), "arch/forbidden")]
    );
}

#[test]
fn a_required_pattern_on_the_first_line_of_an_indented_block_does_not_count() {
    let arch = "  required:\n    - {pattern: \"Testing\", in: \"**/AGENTS.md\", message: \"Say how to test\"}\n";
    let indented = "# Agents\n\n    Testing\n";

    assert_eq!(
        findings("md-required-indent", arch, &[("AGENTS.md", indented)]),
        vec![found("AGENTS.md", 1, None, "arch/required")]
    );
}
