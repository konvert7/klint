use super::*;

const TS: &str = "a.ts";

fn ts(source: &str) -> Vec<(usize, u32)> {
    degrees(TS, source)
}

#[test]
fn nested_for_of_over_the_same_array_is_degree_two_at_the_inner_loop() {
    assert_eq!(
        ts("for (const a of xs) {\n  for (const b of xs) {}\n}\n"),
        [(2, 2)]
    );
}

#[test]
fn the_report_covers_the_inner_loop_head() {
    assert_eq!(
        reported_text(TS, "for (const a of xs) {\n  for (const b of xs) {}\n}\n"),
        ["for (const b of xs) {}"]
    );
}

#[test]
fn an_index_triangle_bounded_by_the_outer_counter_counts() {
    let source = "for (let i = 0; i < n; i++) {\n  for (let j = 0; j < i; j++) {}\n}\n";
    assert_eq!(ts(source), [(2, 2)]);
}

#[test]
fn index_loops_over_the_same_length_count() {
    let source =
        "for (let i = 0; i < xs.length; i++) {\n  for (let j = i + 1; j < xs.length; j++) {}\n}\n";
    assert_eq!(ts(source), [(2, 2)]);
}

#[test]
fn a_countdown_loop_takes_its_collection_from_the_start_value() {
    let source = "for (let i = xs.length - 1; i >= 0; i--) {\n  for (const y of xs) {}\n}\n";
    assert_eq!(ts(source), [(2, 2)]);
}

#[test]
fn for_each_inside_a_for_over_the_same_array_counts() {
    assert_eq!(
        ts("for (const a of xs) {\n  xs.forEach((b) => use(a, b));\n}\n"),
        [(2, 2)]
    );
}

#[test]
fn every_hidden_scan_method_inside_a_loop_counts() {
    for scan in [
        "xs.includes(a)",
        "xs.indexOf(a)",
        "xs.find((b) => b === a)",
        "xs.filter((b) => b > a)",
        "xs.some((b) => b === a)",
    ] {
        let source = format!("for (const a of xs) {{\n  use({scan});\n}}\n");
        assert_eq!(ts(&source), [(2, 2)], "{scan}");
    }
}

#[test]
fn a_hidden_scan_through_a_wrapper_counts() {
    let source = "for (const k of Object.keys(obj)) {\n  if (Object.keys(obj).includes(k)) {}\n}\n";
    assert_eq!(ts(source), [(2, 2)]);
}

#[test]
fn the_dedup_push_pattern_counts() {
    let source =
        "const out = [];\nfor (const x of xs) {\n  if (!out.includes(x)) out.push(x);\n}\n";
    assert_eq!(ts(source), [(3, 2)]);
}

#[test]
fn spreading_the_accumulator_in_a_loop_counts() {
    assert_eq!(
        ts("let acc = [];\nfor (const x of xs) {\n  acc = [...acc, x];\n}\n"),
        [(3, 2)]
    );
}

#[test]
fn concat_onto_the_accumulator_in_a_loop_counts() {
    assert_eq!(
        ts("let acc = [];\nfor (const x of xs) {\n  acc = acc.concat(x);\n}\n"),
        [(3, 2)]
    );
}

#[test]
fn spreading_the_reduce_accumulator_counts() {
    assert_eq!(
        ts("const r = xs.reduce((acc, x) => [...acc, x], []);\n"),
        [(1, 2)]
    );
    assert_eq!(
        ts("const r = xs.reduce((acc, x) => ({ ...acc, [x.id]: x }), {});\n"),
        [(1, 2)]
    );
    assert_eq!(
        ts("const r = xs.reduce((acc, x) => acc.concat(x), []);\n"),
        [(1, 2)]
    );
}

#[test]
fn pushing_into_the_reduce_accumulator_is_linear() {
    assert_eq!(
        ts("const r = xs.reduce((acc, x) => {\n  acc.push(x);\n  return acc;\n}, []);\n"),
        []
    );
}

#[test]
fn a_triple_nest_is_one_degree_three_finding() {
    let source =
        "for (const a of xs) {\n  for (const b of xs) {\n    for (const c of xs) {}\n  }\n}\n";
    assert_eq!(ts(source), [(3, 3)]);
}

#[test]
fn nested_loops_over_unrelated_arrays_are_silent_unless_configured() {
    let source = "for (const a of xs) {\n  for (const b of ys) {}\n}\n";
    assert_eq!(ts(source), []);
    assert_eq!(degrees_with(TS, source, UNRELATED), [(2, 2)]);
}

#[test]
fn unrelated_mode_names_every_input() {
    let source = "for (const a of xs) {\n  for (const b of ys) {}\n}\n";
    assert_eq!(found(TS, source, UNRELATED)[0].inputs, ["xs", "ys"]);
}

#[test]
fn traversing_a_property_of_the_element_is_linear() {
    let source = "for (const u of users) {\n  for (const r of u.roles) {}\n}\n";
    assert_eq!(ts(source), []);
    assert_eq!(degrees_with(TS, source, UNRELATED), []);
}

#[test]
fn a_literal_array_or_string_receiver_is_constant() {
    let source =
        "for (const x of xs) {\n  if ([\"a\", \"b\"].includes(x) || \"ab\".includes(x)) {}\n}\n";
    assert_eq!(degrees_with(TS, source, UNRELATED), []);
}

#[test]
fn a_constant_inner_loop_is_silent() {
    let source = "for (const x of xs) {\n  for (let i = 0; i < 3; i++) {}\n}\n";
    assert_eq!(degrees_with(TS, source, UNRELATED), []);
}

#[test]
fn while_loops_have_an_unknown_source() {
    let source = "while (a) {\n  while (b) {}\n}\n";
    assert_eq!(ts(source), []);
    assert_eq!(degrees_with(TS, source, UNRELATED), [(2, 2)]);
}

#[test]
fn copying_the_accumulator_in_a_while_loop_counts() {
    assert_eq!(
        ts("while (more()) {\n  acc = [...acc, next()];\n}\n"),
        [(2, 2)]
    );
}

#[test]
fn a_nested_function_that_is_not_a_callback_starts_fresh() {
    let source = "for (const a of xs) {\n  const f = () => xs.includes(a);\n}\n";
    assert_eq!(ts(source), []);
}

#[test]
fn chained_iteration_methods_are_sequential_not_nested() {
    assert_eq!(
        ts("const r = xs.filter((x) => x.ok).map((x) => x.id);\n"),
        []
    );
}

#[test]
fn a_set_lookup_is_not_a_scan() {
    assert_eq!(
        ts("const s = new Set(xs);\nfor (const x of xs) {\n  s.has(x);\n}\n"),
        []
    );
}

#[test]
fn a_scan_of_an_unrelated_receiver_is_silent() {
    assert_eq!(
        ts("for (const x of xs) {\n  if (name.includes(x)) {}\n}\n"),
        []
    );
}

#[test]
fn degree_three_silences_a_double_nest() {
    let settings = PolynomialSettings {
        degree: 3,
        unrelated: false,
    };
    let source = "for (const a of xs) {\n  for (const b of xs) {}\n}\n";
    assert_eq!(degrees_with(TS, source, settings), []);
}

#[test]
fn sibling_nests_are_reported_separately() {
    let source = "for (const a of xs) {\n  xs.includes(a);\n}\nfor (const b of ys) {\n  ys.includes(b);\n}\n";
    assert_eq!(ts(source), [(2, 2), (5, 2)]);
}

#[test]
fn a_multi_line_chain_is_reported_at_the_method_name() {
    let source = "for (const a of xs) {\n  xs\n    .filter((b) => b === a);\n}\n";
    assert_eq!(reported_text(TS, source), ["filter((b) => b === a)"]);
    assert_eq!(ts(source), [(3, 2)]);
}

#[test]
fn object_entries_of_different_objects_are_unrelated() {
    let source = "for (const [k, o] of Object.entries(owners)) {\n  for (const [n, v] of Object.entries(values)) {}\n}\n";
    assert_eq!(ts(source), []);
}

#[test]
fn a_two_bound_slice_is_a_window_not_the_whole_array() {
    let source =
        "for (let i = 0; i < items.length; i += 8) {\n  items.slice(i, i + 8).map(run);\n}\n";
    assert_eq!(ts(source), []);
    assert_eq!(
        ts("for (const a of xs) {\n  xs.slice(1).map(run);\n}\n"),
        [(2, 2)]
    );
}

#[test]
fn a_run_from_the_outer_counter_has_its_own_length() {
    let source =
        "for (let i = 0; i < xs.length; i++) {\n  for (let k = i; k < i + len; k++) {}\n}\n";
    assert_eq!(ts(source), []);
}

#[test]
fn a_scan_in_a_loop_over_a_call_result_is_named_by_the_scanned_array() {
    let source = "for (const fix of sorted(fixes)) {\n  if (applied.some((a) => a === fix)) continue;\n  applied.push(fix);\n}\n";
    assert_eq!(found(TS, source, RELATED)[0].inputs, ["applied"]);
}

#[test]
fn two_sibling_scans_that_both_reach_keep_the_enclosing_loop_silent() {
    let source = "for (const a of xs) {\n  for (const b of xs) {\n    xs.includes(a);\n    xs.includes(b);\n  }\n}\n";
    assert_eq!(ts(source), [(3, 3), (4, 3)]);
}

#[test]
fn a_constant_loop_between_two_reaching_loops_passes_the_finding_up() {
    let source = "for (const a of xs) {\n  for (const b of xs) {\n    for (const c of [1, 2]) {\n      xs.includes(b);\n    }\n  }\n}\n";
    assert_eq!(ts(source), [(4, 3)]);
}

#[test]
fn a_push_outside_the_loop_does_not_tie_the_scan_to_it() {
    let source = "seen.push(first);\nfor (const a of xs) {\n  if (seen.includes(a)) {}\n}\n";
    assert_eq!(ts(source), []);
}

#[test]
fn a_scan_of_an_enclosing_loop_collection_is_named_by_it_even_when_pushed_inside() {
    let source = "for (const a of xs) {\n  for (const b of ys) {\n    if (!xs.includes(b)) xs.push(b);\n  }\n}\n";
    assert_eq!(found(TS, source, RELATED)[0].inputs, ["xs"]);
}

#[test]
fn a_countdown_to_the_outer_counter_is_a_triangle() {
    let source =
        "for (let i = 0; i < xs.length; i++) {\n  for (let j = xs.length - 1; i < j; j--) {}\n}\n";
    assert_eq!(ts(source), [(2, 2)]);
}

#[test]
fn a_bound_on_the_left_of_greater_than_counts() {
    let source = "for (const a of xs) {\n  for (let j = 0; xs.length > j; j++) {}\n}\n";
    assert_eq!(ts(source), [(2, 2)]);
}

#[test]
fn a_condition_that_does_not_test_the_counter_gives_no_bound() {
    for condition in ["budget > 0", "spent < budget"] {
        let source = format!(
            "for (const a of xs) {{\n  for (let j = xs.length; {condition}; j--) {{}}\n}}\n"
        );
        assert_eq!(ts(&source), [], "{condition}");
    }
}

#[test]
fn a_countdown_started_by_assignment_takes_its_collection_from_the_start() {
    let source = "for (const a of xs) {\n  for (j = xs.length - 1; j >= 0; j--) {}\n}\n";
    assert_eq!(ts(source), [(2, 2)]);
}

#[test]
fn type_assertions_and_non_null_marks_unwrap_to_the_collection() {
    for inner in ["xs!", "(xs as string[])"] {
        let source = format!("for (const a of xs) {{\n  for (const b of {inner}) {{}}\n}}\n");
        assert_eq!(ts(&source), [(2, 2)], "{inner}");
    }
}

#[test]
fn two_properties_of_one_object_are_unrelated() {
    let source = "for (const a of order.items) {\n  for (const b of order.tags) {}\n}\n";
    assert_eq!(ts(source), []);
}

#[test]
fn a_scan_in_the_argument_of_another_scan_counts() {
    let source = "for (const a of xs) {\n  ys.includes(xs.indexOf(a));\n}\n";
    assert_eq!(ts(source), [(2, 2)]);
}

#[test]
fn assigning_a_fresh_array_is_not_an_accumulator_copy() {
    for value in ["[x]", "[...base, x]", "base.concat(x)"] {
        let source = format!("for (const x of xs) {{\n  acc = {value};\n}}\n");
        assert_eq!(ts(&source), [], "{value}");
    }
}

#[test]
fn a_reduce_returning_a_fresh_array_is_linear() {
    assert_eq!(ts("xs.reduce((acc, x) => [x], []);\n"), []);
}

#[test]
fn a_constant_loop_passes_up_findings_from_its_head_and_body() {
    let source = "for (const a of xs) {\n  for (const b of xs) {\n    for (const c of [xs.indexOf(b)]) {\n      xs.includes(c);\n    }\n  }\n}\n";
    assert_eq!(ts(source), [(3, 3), (4, 3)]);
}

#[test]
fn an_arithmetic_bound_keys_by_its_left_side() {
    for bound in ["xs.length - 1", "xs.length + 1"] {
        let source =
            format!("for (const a of xs) {{\n  for (let j = 0; j < {bound}; j++) {{}}\n}}\n");
        assert_eq!(ts(&source), [(2, 2)], "{bound}");
    }
}

#[test]
fn an_unknown_method_on_the_collection_is_not_unwrapped() {
    let source = "for (const a of xs) {\n  for (const b of xs.neighbours(a)) {}\n}\n";
    assert_eq!(ts(source), []);
}

#[test]
fn spreading_a_collection_into_an_array_unwraps_to_it() {
    assert_eq!(
        ts("for (const a of xs) {\n  for (const b of [...xs]) {}\n}\n"),
        [(2, 2)]
    );
}

#[test]
fn an_array_literal_without_spread_is_constant_in_unrelated_mode() {
    let source = "for (const a of xs) {\n  for (const c of [a]) {}\n}\n";
    assert_eq!(degrees_with(TS, source, UNRELATED), []);
}

#[test]
fn a_stack_the_loop_also_pops_is_not_filled_by_it() {
    for drain in ["stack.pop()", "stack.shift()", "stack.splice(0, 1)"] {
        let source = format!(
            "for (const x of xs) {{\n  {drain};\n  stack.push(x);\n  if (stack.includes(x)) {{}}\n}}\n"
        );
        assert_eq!(ts(&source), [], "{drain}");
    }
}
