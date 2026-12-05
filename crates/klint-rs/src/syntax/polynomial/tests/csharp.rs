use super::*;

const CS: &str = "a.cs";

fn cs(body: &str) -> Vec<(usize, u32)> {
    degrees(CS, &format!("class C {{\nvoid F() {{\n{body}}}\n}}\n"))
}

#[test]
fn nested_foreach_over_the_same_list_counts() {
    assert_eq!(
        cs("foreach (var x in xs) {\n  foreach (var y in xs) {}\n}\n"),
        [(4, 2)]
    );
}

#[test]
fn an_index_triangle_counts() {
    let body = "for (int i = 0; i < xs.Count; i++) {\n  for (int j = 0; j < i; j++) {}\n}\n";
    assert_eq!(cs(body), [(4, 2)]);
}

#[test]
fn contains_inside_a_loop_over_the_same_list_counts() {
    assert_eq!(
        cs("foreach (var x in xs) {\n  if (xs.Contains(x)) {}\n}\n"),
        [(4, 2)]
    );
}

#[test]
fn a_linq_scan_inside_a_loop_counts() {
    assert_eq!(
        cs("foreach (var x in xs) {\n  xs.Any(y => y == x);\n}\n"),
        [(4, 2)]
    );
}

#[test]
fn concatenating_onto_the_accumulator_counts() {
    assert_eq!(
        cs("foreach (var x in xs) {\n  acc = acc.Concat(new[] { x }).ToList();\n}\n"),
        [(4, 2)]
    );
}

#[test]
fn nested_loops_over_unrelated_lists_are_silent() {
    assert_eq!(
        cs("foreach (var x in xs) {\n  foreach (var y in ys) {}\n}\n"),
        []
    );
}

#[test]
fn a_run_from_the_outer_counter_has_its_own_length() {
    let body = "for (int i = 0; i < xs.Count; i++) {\n  for (int k = i; k < i + len; k++) {}\n}\n";
    assert_eq!(cs(body), []);
}

#[test]
fn a_scan_inside_a_linq_lambda_counts() {
    assert_eq!(cs("var d = xs.Any(x => xs.Contains(x));\n"), [(3, 2)]);
}

#[test]
fn a_scan_in_the_argument_of_another_scan_counts() {
    assert_eq!(
        cs("foreach (var x in xs) {\n  ys.Contains(xs.IndexOf(x));\n}\n"),
        [(4, 2)]
    );
}

#[test]
fn walking_a_lambda_element_property_is_linear_in_unrelated_mode() {
    let body = "xs.ForEach(x => x.Tags.ForEach(t => Use(t)));\n";
    let source = format!("class C {{\nvoid F() {{\n{body}}}\n}}\n");
    assert_eq!(degrees_with(CS, &source, UNRELATED), []);
}

#[test]
fn a_local_function_starts_fresh() {
    let body = "foreach (var x in xs) {\n  bool Seen() => xs.Contains(x);\n}\n";
    assert_eq!(cs(body), []);
}

#[test]
fn while_loops_count_in_unrelated_mode() {
    let body = "foreach (var x in xs) {\n  while (Next()) {}\n}\n";
    let source = format!("class C {{\nvoid F() {{\n{body}}}\n}}\n");
    assert_eq!(degrees_with(CS, &source, UNRELATED), [(4, 2)]);
}

#[test]
fn the_dedup_add_pattern_counts() {
    let body = "foreach (var x in xs) {\n  if (!seen.Contains(x)) seen.Add(x);\n}\n";
    assert_eq!(cs(body), [(4, 2)]);
}

#[test]
fn a_bound_on_the_left_of_greater_than_counts() {
    let body = "foreach (var x in xs) {\n  for (int j = 0; xs.Count > j; j++) {}\n}\n";
    assert_eq!(cs(body), [(4, 2)]);
}

#[test]
fn a_condition_that_does_not_test_the_counter_gives_no_bound() {
    for condition in ["budget < xs.Count", "xs.Count > budget"] {
        let body =
            format!("foreach (var x in xs) {{\n  for (int j = 0; {condition}; j++) {{}}\n}}\n");
        assert_eq!(cs(&body), [], "{condition}");
    }
}

#[test]
fn wrapped_and_arithmetic_sources_unwrap_to_the_collection() {
    for inner in [
        "foreach (var y in (xs)) {}",
        "foreach (var y in xs.ToList()) {}",
        "for (int j = 0; j < xs.Count - 1; j++) {}",
    ] {
        let body = format!("foreach (var x in xs) {{\n  {inner}\n}}\n");
        assert_eq!(cs(&body), [(4, 2)], "{inner}");
    }
}

#[test]
fn literal_iterables_are_constant_even_in_unrelated_mode() {
    for inner in [
        "foreach (var c in \"abc\") {}",
        "foreach (var c in new[] { 1, 2 }) {}",
        "for (int j = 0; j < 3; j++) {}",
    ] {
        let body = format!("foreach (var x in xs) {{\n  {inner}\n}}\n");
        let source = format!("class C {{\nvoid F() {{\n{body}}}\n}}\n");
        assert_eq!(degrees_with(CS, &source, UNRELATED), [], "{inner}");
    }
}

#[test]
fn concatenating_onto_another_list_is_not_an_accumulator_copy() {
    let body = "foreach (var x in xs) {\n  acc = other.Concat(x).ToList();\n}\n";
    assert_eq!(cs(body), []);
}

#[test]
fn a_stack_the_loop_also_pops_is_not_filled_by_it() {
    for drain in ["stack.RemoveAt(0)", "stack.Clear()"] {
        let body = format!(
            "foreach (var x in xs) {{\n  {drain};\n  stack.Add(x);\n  stack.Contains(x);\n}}\n"
        );
        assert_eq!(cs(&body), [], "{drain}");
    }
}
