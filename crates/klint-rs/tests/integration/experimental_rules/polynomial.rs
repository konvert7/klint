use super::support::*;
use crate::migrate_support::*;
use std::fs::write;

const RULE: &str = "polynomial-complexity";
const NESTED: &str = "export function pairs(xs: number[]) {\n  for (const a of xs) {\n    for (const b of xs) {\n      use(a, b);\n    }\n  }\n}\n";
const UNRELATED: &str = "export function grid(xs: number[], ys: number[]) {\n  for (const a of xs) {\n    for (const b of ys) {}\n  }\n}\n";

fn polynomial_json(entry: &str, files: &[(&str, &str)]) -> serde_json::Value {
    let p = with_source(&experimental(&format!("    {RULE}: {entry}\n")), "");

    for (name, source) in files {
        write(p.root.join("src").join(name), source).expect("write source");
    }

    lint_json(&p.root)
}

#[test]
fn a_nested_loop_over_one_array_is_reported_at_warn_with_its_degree() {
    let json = polynomial_json("warn", &[("a.ts", NESTED)]);
    let found = findings_in(&json, "a.ts", RULE);
    assert_eq!(lines(&found), [3], "{json}");
    assert_eq!(found[0]["severity"], "warn");
    assert_eq!(
        found[0]["message"],
        "This loop nest is O(n^2) over `xs` (2 nested passes) — index it with a Set/Map or sort once."
    );
    assert!(rule_warnings(&json).is_empty(), "{json}");
}

#[test]
fn unrelated_arrays_are_reported_only_with_unrelated_true() {
    let silent = polynomial_json("warn", &[("a.ts", UNRELATED)]);
    assert!(findings_of(&silent, RULE).is_empty(), "{silent}");

    let reported = polynomial_json("{severity: warn, unrelated: true}", &[("a.ts", UNRELATED)]);
    assert_eq!(lines(&findings_of(&reported, RULE)), [3], "{reported}");
}

#[test]
fn degree_three_silences_a_double_nest() {
    let json = polynomial_json("{severity: warn, degree: 3}", &[("a.ts", NESTED)]);
    assert!(findings_of(&json, RULE).is_empty(), "{json}");
    assert!(rule_warnings(&json).is_empty(), "{json}");
}

#[test]
fn a_bad_degree_is_one_config_warning_and_runs_with_two() {
    let json = polynomial_json("{severity: warn, degree: 1}", &[("a.ts", NESTED)]);
    assert_eq!(
        warnings_naming(&json, RULE),
        [
            "Rule \"polynomial-complexity\" has degree 1, which is not an integer of at least 2, so it uses 2."
        ]
    );
    assert_eq!(lines(&findings_of(&json, RULE)), [3], "{json}");
}

#[test]
fn recommended_true_does_not_enable_the_rule() {
    let config = "include: [\"src\"]\nrules:\n  recommended: true\n";
    let json = lint_json(&with_source(config, NESTED).root);
    assert!(findings_of(&json, RULE).is_empty(), "{json}");
}

#[test]
fn the_rule_reads_python_rust_csharp_swift_and_cpp() {
    let json = polynomial_json(
        "error",
        &[
            ("a.py", "for a in xs:\n    for b in xs:\n        pass\n"),
            (
                "b.rs",
                "fn f() {\n    for x in &xs {\n        if xs.contains(x) {}\n    }\n}\n",
            ),
            (
                "c.cs",
                "class C {\nvoid F() {\nforeach (var x in xs) {\n  xs.Any(y => y == x);\n}\n}\n}\n",
            ),
            (
                "d.swift",
                "func f() {\nfor x in xs {\n  acc = acc + [x]\n}\n}\n",
            ),
            (
                "e.cpp",
                "void f() {\nfor (const auto& x : xs) {\n  std::find(xs.begin(), xs.end(), x);\n}\n}\n",
            ),
        ],
    );
    assert_eq!(lines(&findings_in(&json, "a.py", RULE)), [2], "{json}");
    assert_eq!(lines(&findings_in(&json, "b.rs", RULE)), [3], "{json}");
    assert_eq!(lines(&findings_in(&json, "c.cs", RULE)), [4], "{json}");
    assert_eq!(lines(&findings_in(&json, "d.swift", RULE)), [3], "{json}");
    assert_eq!(lines(&findings_in(&json, "e.cpp", RULE)), [3], "{json}");
}

#[test]
fn a_file_with_a_syntax_error_is_skipped() {
    let json = polynomial_json(
        "error",
        &[("a.ts", "for (const a of xs) {\n  for (const b of xs) {\n")],
    );
    assert!(findings_of(&json, RULE).is_empty(), "{json}");
}
