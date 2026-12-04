use super::*;

const SWIFT: &str = "a.swift";

fn swift(body: &str) -> Vec<(usize, u32)> {
    degrees(SWIFT, &format!("func f() {{\n{body}}}\n"))
}

#[test]
fn nested_for_over_the_same_array_counts() {
    assert_eq!(swift("for x in xs {\n  for y in xs {}\n}\n"), [(3, 2)]);
}

#[test]
fn an_indices_triangle_counts() {
    assert_eq!(
        swift("for i in xs.indices {\n  for j in 0..<i {}\n}\n"),
        [(3, 2)]
    );
}

#[test]
fn contains_inside_a_loop_over_the_same_array_counts() {
    assert_eq!(
        swift("for x in xs {\n  if xs.contains(x) {}\n}\n"),
        [(3, 2)]
    );
}

#[test]
fn first_index_inside_a_loop_counts() {
    assert_eq!(
        swift("for x in xs {\n  _ = xs.firstIndex(of: x)\n}\n"),
        [(3, 2)]
    );
}

#[test]
fn for_each_with_a_contains_where_scan_counts() {
    assert_eq!(
        swift("xs.forEach { x in\n  _ = xs.contains(where: { $0 == x })\n}\n"),
        [(3, 2)]
    );
}

#[test]
fn appending_by_copy_counts() {
    assert_eq!(swift("for x in xs {\n  acc = acc + [x]\n}\n"), [(3, 2)]);
}

#[test]
fn nested_loops_over_unrelated_arrays_are_silent() {
    assert_eq!(swift("for x in xs {\n  for y in ys {}\n}\n"), []);
}

#[test]
fn a_member_chain_is_its_own_collection() {
    assert_eq!(
        swift("for x in order.items {\n  for y in order.items {}\n}\n"),
        [(3, 2)]
    );
}

#[test]
fn adding_to_another_array_is_not_an_accumulator_copy() {
    assert_eq!(swift("for x in xs {\n  acc = base + [x]\n}\n"), []);
}

fn swift_unrelated(body: &str) -> Vec<(usize, u32)> {
    degrees_with(SWIFT, &format!("func f() {{\n{body}}}\n"), UNRELATED)
}

#[test]
fn while_loops_count_in_unrelated_mode() {
    assert_eq!(
        swift_unrelated("for x in xs {\n  while next() {}\n}\n"),
        [(3, 2)]
    );
}

#[test]
fn a_nested_function_starts_fresh() {
    let body = "for x in xs {\n  func seen() -> Bool { xs.contains(x) }\n}\n";
    assert_eq!(swift(body), []);
}

#[test]
fn the_dedup_append_pattern_counts() {
    let body = "for x in xs {\n  if !seen.contains(x) { seen.append(x) }\n}\n";
    assert_eq!(swift(body), [(3, 2)]);
}

#[test]
fn ranges_and_enumerated_count_with_their_first_name() {
    for outer in ["for i in 0..<xs.count", "for (i, x) in xs.enumerated()"] {
        let body = format!("{outer} {{\n  for j in 0..<i {{}}\n}}\n");
        assert_eq!(swift(&body), [(3, 2)], "{outer}");
    }
}

#[test]
fn walking_an_element_property_is_linear_in_unrelated_mode() {
    for body in [
        "for order in orders {\n  for item in order.items {}\n}\n",
        "orders.forEach { order in\n  order.items.forEach { print($0) }\n}\n",
        "orders.forEach {\n  $0.items.forEach { print($0) }\n}\n",
    ] {
        assert_eq!(swift_unrelated(body), [], "{body}");
    }
}

#[test]
fn wrapped_and_arithmetic_sources_unwrap_to_the_collection() {
    for inner in ["(xs)", "xs.reversed()", "0..<xs.count - 1"] {
        let body = format!("for x in xs {{\n  for y in {inner} {{}}\n}}\n");
        assert_eq!(swift(&body), [(3, 2)], "{inner}");
    }
}

#[test]
fn an_unknown_method_on_the_collection_is_not_unwrapped() {
    assert_eq!(
        swift("for x in xs {\n  for y in xs.neighbours(of: x) {}\n}\n"),
        []
    );
}

#[test]
fn literal_iterables_are_constant_even_in_unrelated_mode() {
    for literal in ["[1, 2]", "\"ab\"", "0..<3"] {
        let body = format!("for x in xs {{\n  for c in {literal} {{}}\n}}\n");
        assert_eq!(swift_unrelated(&body), [], "{literal}");
    }
}

#[test]
fn a_scan_in_the_argument_of_another_scan_counts() {
    let body = "for x in xs {\n  _ = ys.contains(xs.firstIndex(of: x))\n}\n";
    assert_eq!(swift(body), [(3, 2)]);
}

#[test]
fn a_closure_argument_in_parentheses_is_the_loop_body() {
    let body = "xs.forEach({ x in\n  for y in xs {\n    for z in xs {}\n  }\n})\n";
    assert_eq!(swift(body), [(4, 3)]);
}

#[test]
fn a_stack_the_loop_also_pops_is_not_filled_by_it() {
    for drain in [
        "stack.popLast()",
        "stack.removeLast()",
        "stack.removeFirst()",
        "stack.removeAll()",
    ] {
        let body = format!(
            "for x in xs {{\n  {drain}\n  stack.append(x)\n  if stack.contains(x) {{}}\n}}\n"
        );
        assert_eq!(swift(&body), [], "{drain}");
    }
}
