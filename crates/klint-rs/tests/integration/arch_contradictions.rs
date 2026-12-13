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

type Finding = (usize, String);

const FILES: &[&str] = &[
    "src/a.ts",
    "scripts/b.ts",
    "generated/c.ts",
    "vendor/d.ts",
    "dist/e.js",
];

fn warnings(name: &str, settings: &str, arch: &str) -> Vec<Finding> {
    let project = Project(temp_root(name));
    create_dir_all(project.0.join(".git/info")).expect("create .git");
    write(project.0.join(".gitignore"), "generated/\ndist/\n").expect("write .gitignore");

    for file in FILES {
        let path = project.0.join(file);
        create_dir_all(path.parent().expect("parent dir")).expect("create dirs");
        write(path, "export const x = 1;\n").expect("write file");
    }

    write(
        project.0.join("klint.yaml"),
        format!("{settings}\nrules: {{}}\narch:\n{arch}"),
    )
    .expect("write config");
    let output = run(RunOptions {
        config_dir: project.0.clone(),
    })
    .expect("valid config runs");

    output
        .violations
        .into_iter()
        .filter(|violation| violation.rule == "klint/contradiction")
        .map(|violation| (violation.line, violation.message))
        .collect()
}

fn forbidden_in(scope: &str) -> String {
    format!("  forbidden:\n    - {{pattern: \"x\", in: \"{scope}\", message: \"No x\"}}\n")
}

const INCLUDE_ALL: &str = "include: [\".\", \"!vendor/**\"]";

#[test]
fn a_scope_git_ignores_is_a_contradiction() {
    assert_eq!(
        warnings("contra-ignored", INCLUDE_ALL, &forbidden_in("generated/**")),
        vec![(
            5,
            "\"generated/**\" never applies: generated is git-ignored. Remove the rule, or set respectGitignore: false.".to_string()
        )]
    );
}

#[test]
fn a_scope_include_excludes_is_a_contradiction() {
    assert_eq!(
        warnings("contra-excluded", INCLUDE_ALL, &forbidden_in("vendor/**")),
        vec![(
            5,
            "\"vendor/**\" never applies: vendor is excluded by \"!vendor/**\" in include."
                .to_string()
        )]
    );
}

#[test]
fn a_scope_outside_include_is_a_contradiction() {
    assert_eq!(
        warnings(
            "contra-outside",
            "include: [\"src\"]",
            &forbidden_in("scripts/**")
        ),
        vec![(
            5,
            "\"scripts/**\" never applies: scripts is outside include, so nothing there is linted."
                .to_string()
        )]
    );
}

#[test]
fn a_layer_reached_through_in_is_checked_at_its_definition() {
    let arch = "  layers:\n    gen: [\"generated/**\"]\n  forbidden:\n    - {pattern: \"x\", in: gen, message: \"No x\"}\n";

    assert_eq!(
        warnings("contra-layer", INCLUDE_ALL, arch)
            .into_iter()
            .map(|(line, _)| line)
            .collect::<Vec<_>>(),
        vec![5]
    );
}

#[test]
fn a_forbidden_path_that_git_ignores_is_a_contradiction() {
    let arch = "  paths:\n    - {forbidden: \"dist/**\", message: \"No dist\"}\n";

    assert_eq!(
        warnings("contra-paths", INCLUDE_ALL, arch),
        vec![(
            5,
            "\"dist/**\" never applies: dist is git-ignored. Remove the rule, or set respectGitignore: false.".to_string()
        )]
    );
}

#[test]
fn reachable_missing_and_baseless_scopes_are_not_contradictions() {
    let arch = "  forbidden:\n    - {pattern: \"x\", in: [\"src/**\", \"typo/**\", \"**/*.ts\", \"!generated/**\"], message: \"No x\"}\n  paths:\n    - {forbidden: [\"legacy/**\", \"**/*.orig\"], message: \"Gone\"}\n    - {required: \"src/a.ts\", message: \"Keep\"}\n";

    assert!(warnings("contra-none", INCLUDE_ALL, arch).is_empty());
}

#[test]
fn path_rules_ignore_positive_include_patterns() {
    let arch = "  paths:\n    - {forbidden: \"scripts/**\", message: \"No scripts\"}\n";

    assert!(warnings("contra-paths-include", "include: [\"src\"]", arch).is_empty());
}

#[test]
fn with_gitignore_off_an_ignored_scope_is_fine() {
    let settings = format!("{INCLUDE_ALL}\nrespectGitignore: false");

    assert!(warnings("contra-off", &settings, &forbidden_in("generated/**")).is_empty());
}

#[test]
fn a_missing_folder_outside_include_is_not_a_contradiction() {
    assert!(
        warnings(
            "contra-missing-outside",
            "include: [\"src\"]",
            &forbidden_in("nowhere/**")
        )
        .is_empty()
    );
}
