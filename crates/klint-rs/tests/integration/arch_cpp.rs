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

fn findings(name: &str, config: &str, files: &[(&str, &str)]) -> Vec<Finding> {
    let project = Project(temp_root(name));

    for (file, text) in files {
        let path = project.0.join(file);
        create_dir_all(path.parent().expect("parent dir")).expect("create dirs");
        write(path, text).expect("write file");
    }

    write(
        project.0.join("klint.yaml"),
        format!("include: [\".\"]\n{config}"),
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
        .map(|violation| (violation.file, violation.line, violation.rule))
        .collect();
    found.sort();
    found
}

fn found(file: &str, line: usize, rule: &str) -> Finding {
    (file.to_string(), line, rule.to_string())
}

#[test]
fn a_source_glob_covers_every_cpp_extension() {
    let config = "rules: {}\narch:\n  forbidden:\n    - {pattern: \"printf(\", in: [\"src/**\"], message: \"Use the logger\"}\n";
    let files: Vec<(String, &str)> = ["cpp", "cc", "cxx", "c++", "hpp", "hh", "hxx", "h++", "h"]
        .iter()
        .map(|ext| (format!("src/a.{ext}"), "void f() {\n  printf(\"x\");\n}\n"))
        .collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(f, t)| (f.as_str(), *t)).collect();

    let reported = findings("cpp-forbidden", config, &files);

    assert_eq!(reported.len(), 9, "{reported:?}");
    assert!(
        reported
            .iter()
            .all(|(_, line, rule)| *line == 2 && rule == "arch/forbidden")
    );
}

#[test]
fn a_c_source_is_not_read_as_cpp() {
    let config = "rules: {}\narch:\n  forbidden:\n    - {pattern: \"printf(\", in: [\"src/**\"], message: \"Use the logger\"}\n";

    let reported = findings(
        "cpp-c-source",
        config,
        &[("src/a.c", "void f() { printf(\"x\"); }\n")],
    );

    assert_eq!(reported, Vec::new());
}

#[test]
fn max_lines_counts_a_cpp_file() {
    let config = "rules: {}\narch:\n  maxLines:\n    - {limit: 2, in: [\"src/**\"]}\n";

    let reported = findings(
        "cpp-max-lines",
        config,
        &[("src/a.cpp", "int a;\nint b;\nint c;\n")],
    );

    assert_eq!(reported, vec![found("src/a.cpp", 3, "arch/max-lines")]);
}

#[test]
fn rules_without_a_cpp_model_stay_quiet_on_cpp() {
    let config = "rules:\n  core:\n    cognitive-complexity: {warn: 1, error: 1}\n    naming-convention: error\n  experimental:\n    polynomial-complexity: error\n";
    let source = "int Bad_Name(int a) {\n  if (a) { if (a) { if (a) { return 1; } } }\n  for (int i = 0; i < a; i++) { for (int j = 0; j < a; j++) { g(i, j); } }\n  return 0;\n}\n";

    let reported = findings("cpp-unmodelled", config, &[("src/a.cpp", source)]);

    assert_eq!(reported, Vec::new());
}

const COMMENT_BLOCK: &str =
    "rules: {}\narch:\n  maxCommentBlock:\n    - {limit: 1, in: [\"src/**\"]}\n";

#[test]
fn a_tall_plain_comment_block_in_cpp_is_reported() {
    let source = "int a;\n// one\n/* two\n   three */\nint b;\n";

    let reported = findings("cpp-comment-block", COMMENT_BLOCK, &[("src/a.cpp", source)]);

    assert_eq!(
        reported,
        vec![found("src/a.cpp", 3, "arch/max-comment-block")]
    );
}

#[test]
fn doxygen_doc_comments_are_free_in_cpp() {
    let source = "/// Adds.\n/// Twice.\nint add();\n//! Qt style.\n//! Twice.\nint sub();\n/** Block.\n * doc. */\nint mul();\n/*! Qt block.\n * doc. */\nint div();\n";

    let reported = findings("cpp-doc-comments", COMMENT_BLOCK, &[("src/a.hpp", source)]);

    assert_eq!(reported, Vec::new());
}

#[test]
fn a_comment_inside_a_string_is_not_a_cpp_comment() {
    let source = "const char* a = \"// not\";\nconst char* b = \"/* not */\";\n";

    let reported = findings(
        "cpp-comment-string",
        COMMENT_BLOCK,
        &[("src/a.cpp", source)],
    );

    assert_eq!(reported, Vec::new());
}

const UI_DENIES_DATA: &str = "rules: {}\narch:\n  layers:\n    ui: [\"src/ui/**\"]\n    data: [\"src/data/**\"]\n  imports:\n    - from: ui\n      deny: data\n      message: \"UI must not include data headers\"\n";

#[test]
fn a_relative_quoted_include_across_layers_is_reported() {
    let view = "#include \"../data/store.h\"\n#ifdef DEBUG\n#include \"../data/debug.h\"\n#endif\nint view();\n";
    let files = [
        ("src/ui/view.cpp", view),
        ("src/data/store.h", "int store();\n"),
        ("src/data/debug.h", "int debug();\n"),
    ];

    let reported = findings("cpp-include-deny", UI_DENIES_DATA, &files);

    assert_eq!(
        reported,
        vec![
            found("src/ui/view.cpp", 1, "arch/imports"),
            found("src/ui/view.cpp", 3, "arch/imports"),
        ]
    );
}

#[test]
fn a_quoted_include_missing_where_it_points_stays_unresolved() {
    let view = "#include \"../data/generated.h\"\nint view();\n";
    let files = [
        ("src/ui/view.cpp", view),
        ("build/data/generated.h", "int generated();\n"),
    ];

    let reported = findings("cpp-include-unresolved", UI_DENIES_DATA, &files);

    assert_eq!(reported, Vec::new());
}

#[test]
fn a_system_include_never_resolves_next_to_the_file() {
    let view = "#include <store.h>\nint view();\n";
    let files = [
        ("src/data/view.cpp", view),
        ("src/data/store.h", "int store();\n"),
    ];
    let config = "rules: {}\narch:\n  layers:\n    data: [\"src/data/**\"]\n  imports:\n    - from: data\n      deny: data\n      message: \"no\"\n";

    let reported = findings("cpp-include-system", config, &files);

    assert_eq!(reported, Vec::new());
}

#[test]
fn deny_packages_matches_the_include_path_in_either_form() {
    let source = "#include <boost/asio.hpp>\n#include \"boost/json.hpp\"\n#include <boostrap.h>\n#include <vector>\n#define HEADER <boost/x.hpp>\n#include HEADER\n";
    let config = "rules: {}\narch:\n  imports:\n    - from: [\"src/**\"]\n      deny-packages: [boost]\n      message: \"No Boost\"\n";

    let reported = findings("cpp-deny-packages", config, &[("src/a.cpp", source)]);

    assert_eq!(
        reported,
        vec![
            found("src/a.cpp", 1, "arch/imports"),
            found("src/a.cpp", 2, "arch/imports"),
        ]
    );
}

fn ui_denies_data_with(include_dirs: &str) -> String {
    UI_DENIES_DATA.replace(
        "arch:\n",
        &format!("arch:\n  includeDirs: {include_dirs}\n"),
    )
}

#[test]
fn include_dirs_resolve_quoted_and_system_includes() {
    let view = "#include \"data/store.h\"\n#include <data/cache.h>\nint view();\n";
    let files = [
        ("src/ui/view.cpp", view),
        ("src/data/store.h", "int store();\n"),
        ("src/data/cache.h", "int cache();\n"),
    ];

    let reported = findings(
        "cpp-include-dirs",
        &ui_denies_data_with("[\"src\"]"),
        &files,
    );

    assert_eq!(
        reported,
        vec![
            found("src/ui/view.cpp", 1, "arch/imports"),
            found("src/ui/view.cpp", 2, "arch/imports"),
        ]
    );
}

#[test]
fn the_first_include_dir_holding_the_header_wins() {
    let view = "#include <data/store.h>\nint view();\n";
    let files = [
        ("src/ui/view.cpp", view),
        ("src/ui/gen/data/store.h", "int generated();\n"),
        ("src/data/store.h", "int store();\n"),
    ];

    let first_allowed = findings(
        "cpp-include-order-a",
        &ui_denies_data_with("[\"src/ui/gen\", \"src\"]"),
        &files,
    );
    let first_denied = findings(
        "cpp-include-order-b",
        &ui_denies_data_with("[\"src\", \"src/ui/gen\"]"),
        &files,
    );

    assert_eq!(first_allowed, Vec::new());
    assert_eq!(
        first_denied,
        vec![found("src/ui/view.cpp", 1, "arch/imports")]
    );
}

#[test]
fn a_quoted_include_prefers_the_including_files_directory() {
    let view = "#include \"store.h\"\nint view();\n";
    let files = [
        ("src/ui/view.cpp", view),
        ("src/ui/store.h", "int local();\n"),
        ("src/data/store.h", "int store();\n"),
    ];

    let reported = findings(
        "cpp-include-own-dir",
        &ui_denies_data_with("[\"src/data\"]"),
        &files,
    );

    assert_eq!(reported, Vec::new());
}

#[test]
fn deny_packages_still_applies_to_a_vendored_copy_an_include_dir_finds() {
    let config = "rules: {}\narch:\n  includeDirs: [\"third_party\"]\n  imports:\n    - from: [\"src/**\"]\n      deny-packages: [boost]\n      message: \"No Boost\"\n";
    let files = [
        ("src/a.cpp", "#include <boost/asio.hpp>\n"),
        ("third_party/boost/asio.hpp", "int asio();\n"),
    ];

    let reported = findings("cpp-include-vendored", config, &files);

    assert_eq!(reported, vec![found("src/a.cpp", 1, "arch/imports")]);
}

#[test]
fn outside_cpp_a_resolved_project_module_is_not_a_denied_package() {
    let config = "rules: {}\narch:\n  imports:\n    - from: [\"src/**\"]\n      deny-packages: [helpers]\n      message: \"No helpers package\"\n";
    let files = [
        ("src/app.py", "import helpers\n"),
        ("src/helpers.py", "def f():\n    pass\n"),
    ];

    let reported = findings("cpp-contrast-python", config, &files);

    assert_eq!(reported, Vec::new());
}
