use super::*;

const RS: &str = "a.rs";

fn rs(body: &str) -> Vec<(usize, u32)> {
    degrees(RS, &format!("fn f() {{\n{body}}}\n"))
}

#[test]
fn nested_for_over_the_same_vec_counts() {
    assert_eq!(
        rs("    for x in &xs {\n        for y in xs.iter() {}\n    }\n"),
        [(3, 2)]
    );
}

#[test]
fn a_range_triangle_counts() {
    assert_eq!(
        rs("    for i in 0..xs.len() {\n        for j in 0..i {}\n    }\n"),
        [(3, 2)]
    );
}

#[test]
fn contains_inside_a_loop_over_the_same_vec_counts() {
    assert_eq!(
        rs("    for x in &xs {\n        if xs.contains(x) {}\n    }\n"),
        [(3, 2)]
    );
}

#[test]
fn an_iterator_scan_inside_a_loop_counts() {
    assert_eq!(
        rs("    for x in &xs {\n        xs.iter().position(|y| y == x);\n    }\n"),
        [(3, 2)]
    );
}

#[test]
fn for_each_with_a_nested_scan_counts() {
    assert_eq!(
        rs("    xs.iter().for_each(|x| {\n        xs.iter().any(|y| y == x);\n    });\n"),
        [(3, 2)]
    );
}

#[test]
fn concatenating_onto_the_accumulator_counts() {
    assert_eq!(
        rs("    for x in &xs {\n        acc = [acc, vec![*x]].concat();\n    }\n"),
        [(3, 2)]
    );
}

#[test]
fn nested_loops_over_unrelated_vecs_are_silent() {
    let source = "    for x in &xs {\n        for y in &ys {}\n    }\n";
    assert_eq!(rs(source), []);
}

#[test]
fn a_two_bound_index_range_is_a_window() {
    assert_eq!(
        rs("    for i in 0..xs.len() {\n        for x in &xs[i..i + 8] {}\n    }\n"),
        []
    );
    assert_eq!(
        rs("    for i in 0..xs.len() {\n        for x in &xs[..i] {}\n    }\n"),
        [(3, 2)]
    );
}

#[test]
fn while_loops_count_in_unrelated_mode() {
    let body = "    for x in &xs {\n        while let Some(y) = stack.pop() {}\n    }\n";
    let found = degrees_with(RS, &format!("fn f() {{\n{body}}}\n"), UNRELATED);
    assert_eq!(found, [(3, 2)]);
}

#[test]
fn an_arithmetic_range_end_unwraps_to_the_collection() {
    assert_eq!(
        rs("    for x in &xs {\n        for j in 0..xs.len() - 1 {}\n    }\n"),
        [(3, 2)]
    );
}

#[test]
fn literal_iterables_are_constant_even_in_unrelated_mode() {
    for literal in ["[1, 2]", "\"ab\".chars()", "vec![1, 2]", "0..3"] {
        let body = format!("    for x in &xs {{\n        for c in {literal} {{}}\n    }}\n");
        let found = degrees_with(RS, &format!("fn f() {{\n{body}}}\n"), UNRELATED);
        assert_eq!(found, [], "{literal}");
    }
}

#[test]
fn an_unknown_method_on_the_collection_is_not_unwrapped() {
    assert_eq!(
        rs("    for x in &xs {\n        for y in xs.neighbours(x) {}\n    }\n"),
        []
    );
}

#[test]
fn a_closure_that_is_not_a_callback_starts_fresh() {
    assert_eq!(
        rs("    for x in &xs {\n        let seen = |y| xs.contains(y);\n    }\n"),
        []
    );
}

#[test]
fn the_dedup_push_pattern_counts() {
    let body = "    for x in &xs {\n        if !seen.contains(x) {\n            seen.push(*x);\n        }\n    }\n";
    assert_eq!(rs(body), [(3, 2)]);
}

#[test]
fn enumerate_counts_with_its_first_name() {
    let body = "    for (i, x) in xs.iter().enumerate() {\n        for j in 0..i {}\n    }\n";
    assert_eq!(rs(body), [(3, 2)]);
}

#[test]
fn a_scan_in_the_argument_of_another_scan_counts() {
    let body = "    for x in &xs {\n        ys.contains(&xs.iter().position(|y| y == x));\n    }\n";
    assert_eq!(rs(body), [(3, 2)]);
}

#[test]
fn only_concat_with_the_accumulator_is_a_copy() {
    for value in ["[base, x].concat()", "[acc, x].map(|v| v + 1)"] {
        let body = format!("    for x in &xs {{\n        acc = {value};\n    }}\n");
        assert_eq!(rs(&body), [], "{value}");
    }
}

#[test]
fn a_stack_the_loop_also_pops_is_not_filled_by_it() {
    for drain in [
        "stack.pop()",
        "stack.pop_front()",
        "stack.clear()",
        "stack.truncate(1)",
    ] {
        let body = format!(
            "    for x in &xs {{\n        {drain};\n        stack.push(*x);\n        if stack.contains(x) {{}}\n    }}\n"
        );
        assert_eq!(rs(&body), [], "{drain}");
    }
}
