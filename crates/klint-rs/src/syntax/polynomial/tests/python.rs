use super::*;

const PY: &str = "a.py";

fn py(source: &str) -> Vec<(usize, u32)> {
    degrees(PY, source)
}

#[test]
fn nested_for_over_the_same_list_counts() {
    assert_eq!(
        py("for a in xs:\n    for b in xs:\n        pass\n"),
        [(2, 2)]
    );
}

#[test]
fn range_len_loops_over_the_same_list_count() {
    let source = "for i in range(len(xs)):\n    for j in range(i + 1, len(xs)):\n        pass\n";
    assert_eq!(py(source), [(2, 2)]);
}

#[test]
fn a_range_bounded_by_the_outer_counter_counts() {
    assert_eq!(
        py("for i in range(n):\n    for j in range(i):\n        pass\n"),
        [(2, 2)]
    );
}

#[test]
fn enumerate_and_items_unwrap_to_the_collection() {
    let source = "for i, x in enumerate(xs):\n    for k, v in xs.items():\n        pass\n";
    assert_eq!(py(source), [(2, 2)]);
}

#[test]
fn a_comprehension_with_two_clauses_over_one_list_counts() {
    assert_eq!(
        py("pairs = [(a, b) for a in xs for b in xs if a < b]\n"),
        [(1, 2)]
    );
}

#[test]
fn a_comprehension_over_unrelated_lists_is_silent() {
    assert_eq!(py("pairs = [(a, b) for a in xs for b in ys]\n"), []);
}

#[test]
fn a_comprehension_inside_a_loop_counts_its_clauses() {
    let source = "for x in xs:\n    found = [y for y in xs if y == x]\n";
    assert_eq!(py(source), [(2, 2)]);
}

#[test]
fn summing_lists_onto_an_empty_list_counts_on_its_own() {
    assert_eq!(py("flat = sum(lists, [])\n"), [(1, 2)]);
    assert_eq!(py("flat = sum(lists, start=[])\n"), [(1, 2)]);
    assert_eq!(py("total = sum(numbers)\n"), []);
}

#[test]
fn membership_with_in_is_not_counted() {
    assert_eq!(py("for x in xs:\n    if x in xs:\n        pass\n"), []);
}

#[test]
fn while_loops_are_silent_by_default() {
    let source = "while a:\n    while b:\n        pass\n";
    assert_eq!(py(source), []);
    assert_eq!(degrees_with(PY, source, UNRELATED), [(2, 2)]);
}

#[test]
fn a_nested_def_starts_fresh() {
    assert_eq!(
        py("for a in xs:\n    def f():\n        for b in xs:\n            pass\n"),
        []
    );
}

#[test]
fn the_dedup_append_pattern_counts_through_a_comprehension_free_scan() {
    let source = "out = []\nfor x in xs:\n    for y in out:\n        pass\n    out.append(x)\n";
    assert_eq!(py(source), [(3, 2)]);
}

#[test]
fn a_two_bound_slice_is_a_window_and_a_run_has_its_own_length() {
    assert_eq!(
        py("for i in range(0, len(xs), 8):\n    for x in xs[i:i + 8]:\n        pass\n"),
        []
    );
    assert_eq!(
        py("for i in range(len(xs)):\n    for k in range(i, i + n):\n        pass\n"),
        []
    );
    assert_eq!(
        py("for a in xs:\n    for b in xs[1:]:\n        pass\n"),
        [(2, 2)]
    );
}

#[test]
fn enumerate_counts_with_its_first_name() {
    let source = "for i, x in enumerate(xs):\n    for j in range(i):\n        pass\n";
    assert_eq!(py(source), [(2, 2)]);
}

#[test]
fn a_scan_in_an_if_clause_runs_once_per_item() {
    assert_eq!(
        py("ys = [a for a in xs if any(a == b for b in xs)]\n"),
        [(1, 2)]
    );
}

#[test]
fn parenthesized_and_arithmetic_bounds_unwrap_to_the_collection() {
    for inner in ["(xs)", "range(len(xs) - 1)"] {
        let source = format!("for a in xs:\n    for b in {inner}:\n        pass\n");
        assert_eq!(py(&source), [(2, 2)], "{inner}");
    }
}

#[test]
fn literal_iterables_are_constant_even_in_unrelated_mode() {
    for literal in ["\"abc\"", "[1, 2]", "(1, 2)", "{1, 2}", "{1: 2}", "3"] {
        let source = format!("for a in xs:\n    for c in {literal}:\n        pass\n");
        assert_eq!(degrees_with(PY, &source, UNRELATED), [], "{literal}");
    }
}

#[test]
fn a_call_to_an_unknown_function_is_not_unwrapped() {
    assert_eq!(
        py("for a in xs:\n    for b in load(xs):\n        pass\n"),
        []
    );
}

#[test]
fn a_comprehension_with_three_clauses_is_one_finding() {
    assert_eq!(
        py("t = [(a, b, c) for a in xs for b in xs for c in xs]\n"),
        [(1, 3)]
    );
}

#[test]
fn a_stack_the_loop_also_pops_is_not_filled_by_it() {
    let source = "stack = []\nfor entry in entries:\n    level = entry[\"level\"]\n    while stack and stack[-1][0] >= level:\n        stack.pop()\n    stack.append((level, entry[\"title\"]))\n    entry[\"path\"] = [t for _, t in stack]\n";
    assert_eq!(py(source), []);
}

#[test]
fn a_queue_the_loop_drains_or_clears_is_not_filled_by_it() {
    for drain in ["queue.popleft()", "queue.clear()"] {
        let source = format!(
            "for x in xs:\n    queue.append(x)\n    for q in queue:\n        pass\n    {drain}\n"
        );
        assert_eq!(py(&source), [], "{drain}");
    }
}

#[test]
fn a_pop_outside_the_filling_loop_keeps_the_scan_tied_to_it() {
    let source = "out.pop()\nfor x in xs:\n    for y in out:\n        pass\n    out.append(x)\n";
    assert_eq!(py(source), [(3, 2)]);
}
