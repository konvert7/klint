use super::*;

const CPP: &str = "a.cpp";

fn source(body: &str) -> String {
    format!("void f() {{\n{body}}}\n")
}

fn cpp(body: &str) -> Vec<(usize, u32)> {
    degrees(CPP, &source(body))
}

fn cpp_unrelated(body: &str) -> Vec<(usize, u32)> {
    degrees_with(CPP, &source(body), UNRELATED)
}

#[test]
fn nested_range_loops_over_the_same_vector_count() {
    assert_eq!(
        cpp("for (const auto& x : xs) {\n  for (const auto& y : xs) {}\n}\n"),
        [(3, 2)]
    );
}

#[test]
fn an_index_triangle_counts() {
    let body = "for (size_t i = 0; i < xs.size(); ++i) {\n  for (size_t j = 0; j < i; ++j) {}\n}\n";
    assert_eq!(cpp(body), [(3, 2)]);
}

#[test]
fn an_assigned_counter_bounds_the_loop() {
    let body = "for (i = 0; i < xs.size(); ++i) {\n  for (j = 0; j < xs.size(); ++j) {}\n}\n";
    assert_eq!(cpp(body), [(3, 2)]);
}

#[test]
fn an_iterator_loop_keys_by_its_container() {
    let body =
        "for (const auto& x : xs) {\n  for (auto it = xs.begin(); it != xs.end(); ++it) {}\n}\n";
    assert_eq!(cpp(body), [(3, 2)]);
}

#[test]
fn a_std_algorithm_inside_a_loop_over_the_same_vector_counts() {
    for scan in [
        "std::find(xs.begin(), xs.end(), x);",
        "std::count(xs.cbegin(), xs.cend(), x);",
        "std::ranges::find(xs, x);",
        "find(xs.begin(), xs.end(), x);",
        "count_if(xs.cbegin(), xs.cend(), pred);",
        "std::any_of(xs.begin(), xs.end(), [&](int y) { return y == x; });",
    ] {
        let body = format!("for (const auto& x : xs) {{\n  {scan}\n}}\n");
        assert_eq!(cpp(&body), [(3, 2)], "{scan}");
    }
}

#[test]
fn a_scan_inside_an_algorithm_lambda_counts() {
    let body =
        "std::ranges::any_of(xs, [&](int x) { return std::ranges::find(xs, x) != xs.end(); });\n";
    assert_eq!(cpp(body), [(2, 2)]);
}

#[test]
fn member_lookups_and_log_time_algorithms_are_silent() {
    for lookup in [
        "seen.find(x);",
        "seen.count(x);",
        "seen.contains(x);",
        "std::binary_search(xs.begin(), xs.end(), x);",
        "std::lower_bound(xs.begin(), xs.end(), x);",
        "find(xs, x);",
        "find_if(first, last, pred);",
    ] {
        let body = format!("for (const auto& x : xs) {{\n  {lookup}\n}}\n");
        assert_eq!(cpp(&body), [], "{lookup}");
    }
}

#[test]
fn the_dedup_push_back_pattern_counts() {
    let body = "for (const auto& x : xs) {\n  if (std::find(out.begin(), out.end(), x) == out.end()) out.push_back(x);\n}\n";
    assert_eq!(cpp(body), [(3, 2)]);
}

#[test]
fn a_member_vector_filled_through_this_counts() {
    let body = "for (const auto& x : xs) {\n  if (std::ranges::count(this->rows, x) == 0) this->rows.push_back(x);\n}\n";
    assert_eq!(cpp(body), [(3, 2)]);
}

#[test]
fn a_stack_the_loop_also_pops_is_not_filled_by_it() {
    for drain in [
        "stack.pop_back()",
        "stack.clear()",
        "stack.erase(stack.begin())",
    ] {
        let body = format!(
            "for (const auto& x : xs) {{\n  {drain};\n  stack.push_back(x);\n  std::ranges::find(stack, x);\n}}\n"
        );
        assert_eq!(cpp(&body), [], "{drain}");
    }
}

#[test]
fn nested_loops_over_unrelated_vectors_are_silent() {
    assert_eq!(
        cpp("for (const auto& x : xs) {\n  for (const auto& y : ys) {}\n}\n"),
        []
    );
}

#[test]
fn walking_an_element_member_through_an_arrow_is_linear_in_unrelated_mode() {
    for walk in ["u->roles", "u.roles"] {
        let body = format!("for (auto* u : users) {{\n  for (auto& r : {walk}) {{}}\n}}\n");
        assert_eq!(cpp_unrelated(&body), [], "{walk}");
    }
}

#[test]
fn a_run_from_the_outer_counter_has_its_own_length() {
    let body = "for (int i = 0; i < n; i++) {\n  for (int k = i; k < i + len; k++) {}\n}\n";
    assert_eq!(cpp(body), []);
}

#[test]
fn a_bound_on_the_left_of_greater_than_counts() {
    let body = "for (const auto& x : xs) {\n  for (size_t j = 0; xs.size() > j; j++) {}\n}\n";
    assert_eq!(cpp(body), [(3, 2)]);
}

#[test]
fn a_condition_that_does_not_test_the_counter_gives_no_bound() {
    for condition in ["budget < xs.size()", "xs.size() > budget"] {
        let body =
            format!("for (const auto& x : xs) {{\n  for (int j = 0; {condition}; j++) {{}}\n}}\n");
        assert_eq!(cpp(&body), [], "{condition}");
    }
}

#[test]
fn wrapped_and_arithmetic_sources_unwrap_to_the_collection() {
    for inner in [
        "for (const auto& y : (xs)) {}",
        "for (const auto& y : *xs) {}",
        "for (size_t j = 0; j < xs.size() - 1; j++) {}",
        "for (size_t j = 0; j <= xs.length(); j++) {}",
    ] {
        let body = format!("for (const auto& x : xs) {{\n  {inner}\n}}\n");
        assert_eq!(cpp(&body), [(3, 2)], "{inner}");
    }
}

#[test]
fn literal_ranges_are_constant_even_in_unrelated_mode() {
    for inner in [
        "for (int c : {1, 2, 3}) {}",
        "for (char c : \"abc\") {}",
        "for (int j = 0; j < 3; j++) {}",
    ] {
        let body = format!("for (const auto& x : xs) {{\n  {inner}\n}}\n");
        assert_eq!(cpp_unrelated(&body), [], "{inner}");
    }
}

#[test]
fn while_and_do_loops_count_in_unrelated_mode() {
    for inner in ["while (next()) {}", "do {} while (next());"] {
        let body = format!("for (const auto& x : xs) {{\n  {inner}\n}}\n");
        assert_eq!(cpp_unrelated(&body), [(3, 2)], "{inner}");
    }
}

#[test]
fn a_lambda_that_is_not_an_algorithm_callback_starts_fresh() {
    let body = "for (const auto& x : xs) {\n  auto seen = [&] { return std::ranges::find(xs, x) != xs.end(); };\n}\n";
    assert_eq!(cpp(body), []);
}

#[test]
fn an_accumulator_assigned_from_itself_is_not_a_copy() {
    let body = "for (const auto& x : xs) {\n  sum = sum + x;\n  s = s + std::to_string(x);\n}\n";
    assert_eq!(cpp(body), []);
}

#[test]
fn each_function_body_is_its_own_scope() {
    let source = "void f() {\n  for (const auto& x : xs) {}\n}\nvoid g() {\n  for (const auto& y : xs) {}\n}\n";
    assert_eq!(degrees(CPP, source), []);
}

#[test]
fn methods_in_a_class_are_scored() {
    let source = "class C {\n  void f() {\n    for (const auto& x : rows) {\n      for (const auto& y : rows) {}\n    }\n  }\n};\n";
    assert_eq!(degrees(CPP, source), [(4, 2)]);
}

#[test]
fn a_container_declared_in_the_loop_body_is_not_filled_by_that_loop() {
    for declaration in [
        "std::set<int> seen;",
        "std::vector<int> seen{};",
        "auto seen = std::vector<int>();",
    ] {
        let body = format!(
            "for (const auto& x : xs) {{\n  {declaration}\n  seen.insert(x);\n  for (int s : seen) {{}}\n}}\n"
        );
        assert_eq!(cpp(&body), [], "{declaration}");
    }
}

#[test]
fn a_container_declared_outside_the_loop_is_still_filled_by_it() {
    let body = "std::vector<int> seen;\nfor (const auto& x : xs) {\n  seen.push_back(x);\n  for (int s : seen) {}\n}\n";
    assert_eq!(cpp(body), [(5, 2)]);
}

#[test]
fn the_counter_is_the_declared_name_the_condition_tests() {
    let body = "for (int sum = 1, c = 0; c < 256; c++) {\n  sum += f(c);\n  for (int i = lo; i < sum - 1; i++) {}\n}\n";
    assert_eq!(cpp(body), []);
}

#[test]
fn a_scan_in_the_argument_of_another_scan_counts() {
    let body =
        "for (const auto& x : xs) {\n  std::ranges::count(ys, *std::ranges::find(xs, x));\n}\n";
    assert_eq!(cpp(body), [(3, 2)]);
}

#[test]
fn a_bound_set_in_the_initializer_keys_by_its_value() {
    let body =
        "for (const auto& x : xs) {\n  for (size_t j = 0, n = xs.size(); j != n; ++j) {}\n}\n";
    assert_eq!(cpp(body), [(3, 2)]);
}
