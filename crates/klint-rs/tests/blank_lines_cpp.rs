mod blank_lines_support;
mod common;

use blank_lines_support::*;

type Case = (&'static str, &'static str, &'static [u64]);

fn in_function(body: &str) -> String {
    format!("void f() {{\n{body}}}\n")
}

fn before_lines(body: &str) -> Vec<u64> {
    let source = in_function(body);
    let fx = fixture("blank-cpp", &simple(BEFORE), &[("a.cpp", &source)]);
    lines_of(&lint(&fx), BEFORE, "a.cpp")
}

const SETUP: &[Case] = &[
    (
        "declared name used",
        "  auto x = g();\n  if (x) {\n    h();\n  }\n",
        &[],
    ),
    (
        "pointer declarator",
        "  int* p = g();\n  if (p) {\n    h();\n  }\n",
        &[],
    ),
    (
        "reference declarator",
        "  int& r = g();\n  if (r) {\n    h();\n  }\n",
        &[],
    ),
    (
        "second declarator",
        "  int a = 1, b = 2;\n  if (b) {\n    h();\n  }\n",
        &[],
    ),
    (
        "uninitialised",
        "  int a;\n  if (a) {\n    h();\n  }\n",
        &[],
    ),
    (
        "structured binding",
        "  auto [k, v] = g();\n  if (v) {\n    h();\n  }\n",
        &[],
    ),
    (
        "assigned name used",
        "  x = g();\n  if (x) {\n    h();\n  }\n",
        &[],
    ),
    (
        "used by switch",
        "  x = g();\n  switch (x) {\n    case 1:\n      h();\n  }\n",
        &[],
    ),
    (
        "name not used",
        "  x = g();\n  if (z) {\n    h();\n  }\n",
        &[3],
    ),
    (
        "member access is not the name",
        "  x = g();\n  if (s.x) {\n    h();\n  }\n",
        &[3],
    ),
    (
        "member target assigns no name",
        "  s.x = g();\n  if (x) {\n    h();\n  }\n",
        &[3],
    ),
    (
        "call assigns no name",
        "  g(x);\n  if (x) {\n    h();\n  }\n",
        &[3],
    ),
    ("return is never exempt", "  x = g();\n  return x;\n", &[3]),
];

#[test]
fn a_statement_setting_up_the_condition_needs_no_blank_line() {
    for (name, body, expected) in SETUP {
        assert_eq!(before_lines(body), expected.to_vec(), "{name}");
    }
}

const WRAPPED: &[Case] = &[
    (
        "labeled statement",
        "  g();\n  done: if (a) {\n    h();\n  }\n",
        &[3],
    ),
    (
        "attributed statement",
        "  g();\n  [[likely]] if (a) {\n    h();\n  }\n",
        &[3],
    ),
    (
        "labeled setup",
        "  again: x = g();\n  if (x) {\n    h();\n  }\n",
        &[],
    ),
];

#[test]
fn labels_and_attributes_wrap_the_statement_they_mark() {
    for (name, body, expected) in WRAPPED {
        assert_eq!(before_lines(body), expected.to_vec(), "{name}");
    }
}

#[test]
fn a_case_label_value_is_not_a_statement() {
    let body = "  switch (a) {\n    case 1:\n      g();\n      return;\n  }\n";

    assert_eq!(before_lines(body), vec![5]);
}

#[test]
fn a_pragma_line_above_a_loop_separates_it_like_a_blank_line() {
    let body =
        "  g();\n#pragma omp parallel for\n  for (int i = 0; i < n; i++) {\n    h(i);\n  }\n";

    assert_eq!(before_lines(body), Vec::<u64>::new());
}

#[test]
fn statements_inside_an_ifdef_branch_are_not_checked() {
    let body = "  g();\n#ifdef DEBUG\n  h();\n  if (a) {\n    h();\n  }\n#endif\n";

    assert_eq!(before_lines(body), Vec::<u64>::new());
}

#[test]
fn a_braceless_throw_is_an_exiting_guard() {
    let config = config_for(&format!("  {AFTER}:\n    guards: true\n"));
    let source = in_function(
        "  if (!a) throw E();\n  g();\n  if (!b) return;\n  h();\n  if (c) g();\n  h();\n",
    );
    let fx = fixture("blank-cpp-guards", &config, &[("a.cpp", &source)]);

    assert_eq!(lines_of(&lint(&fx), AFTER, "a.cpp"), vec![2, 4]);
}
