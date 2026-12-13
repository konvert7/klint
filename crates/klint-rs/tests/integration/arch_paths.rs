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

type Finding = (String, usize, String);

fn findings(name: &str, arch: &str, files: &[&str], dirs: &[&str]) -> Vec<Finding> {
    let project = Project(temp_root(name));
    create_dir_all(project.0.join(".git/info")).expect("create .git");

    for dir in dirs {
        create_dir_all(project.0.join(dir)).expect("create dir");
    }

    for file in files {
        let path = project.0.join(file);
        create_dir_all(path.parent().expect("parent dir")).expect("create dirs");
        let text = if *file == ".gitignore" {
            "dist/\n"
        } else {
            "x\n"
        };
        write(path, text).expect("write file");
    }

    write(
        project.0.join("klint.yaml"),
        format!(
            "include: [\".\", \"!vendor/**\", \"!**/*.tmp\"]\nrules: {{}}\narch:\n  paths:\n{arch}"
        ),
    )
    .expect("write config");
    let output = run(RunOptions {
        config_dir: project.0.clone(),
    })
    .expect("valid config runs");

    output
        .violations
        .into_iter()
        .filter(|violation| violation.rule == "arch/paths")
        .map(|violation| (violation.file, violation.line, violation.message))
        .collect()
}

fn found(file: &str, line: usize, message: &str) -> Finding {
    (file.to_string(), line, message.to_string())
}

#[test]
fn a_missing_required_path_is_reported_at_its_line_in_the_config() {
    let arch = "    - {required: \"src/lib/auth.ts\", message: \"Auth lives here\"}\n    - {required: [README.md, \"docs/**\"], message: \"Document it\"}\n";

    assert_eq!(
        findings(
            "paths-required",
            arch,
            &["src/lib/auth.ts", "README.md"],
            &[]
        ),
        vec![found("klint.yaml", 6, "Document it")]
    );
}

#[test]
fn a_required_folder_counts_even_when_empty() {
    let arch = "    - {required: docs, message: \"Keep docs/\"}\n";

    assert!(findings("paths-empty-dir", arch, &[], &["docs"]).is_empty());
}

#[test]
fn a_forbidden_folder_is_reported_once_whatever_it_holds() {
    let arch = "    - {forbidden: \"src/legacy/**\", message: \"legacy/ is gone\"}\n";

    assert_eq!(
        findings(
            "paths-forbidden-dir",
            arch,
            &[
                "src/legacy/a.ts",
                "src/legacy/b/logo.png",
                "src/legacy-x/c.ts"
            ],
            &[]
        ),
        vec![found("src/legacy", 1, "legacy/ is gone")]
    );
}

#[test]
fn a_forbidden_glob_reports_every_matching_file_and_empty_folder() {
    let arch =
        "    - {forbidden: [\"**/*.orig\", \"**/tmp\", \"!keep/**\"], message: \"Clean up\"}\n";

    assert_eq!(
        findings(
            "paths-forbidden-glob",
            arch,
            &["a.ts.orig", "src/b.png.orig", "keep/c.orig"],
            &["src/tmp"]
        ),
        vec![
            found("a.ts.orig", 1, "Clean up"),
            found("src/b.png.orig", 1, "Clean up"),
            found("src/tmp", 1, "Clean up"),
        ]
    );
}

#[test]
fn ignored_and_excluded_paths_do_not_count() {
    let arch = "    - {forbidden: [\"dist/**\", \"vendor/**\", \".git\"], message: \"Gone\"}\n    - {required: \"dist/app.js\", message: \"Build first\"}\n";

    assert_eq!(
        findings(
            "paths-ignored",
            arch,
            &[".gitignore", "dist/app.js", "vendor/lib.js"],
            &[]
        ),
        vec![found("klint.yaml", 6, "Build first")]
    );
}

#[test]
fn a_file_include_excludes_does_not_count() {
    let arch = "    - {forbidden: [\"**/*.tmp\", \"**/*.bak\"], message: \"No scratch files\"}\n";

    assert_eq!(
        findings(
            "paths-excluded-file",
            arch,
            &["src/a.bak", "src/b.tmp"],
            &[]
        ),
        vec![found("src/a.bak", 1, "No scratch files")]
    );
}
