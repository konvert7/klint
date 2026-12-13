use crate::complexity_support;

use complexity_support::*;

#[test]
fn cpp_scoring_rows_nesting_and_names_have_the_exact_score() {
    assert_cases(cpp_cases::CASES);
}

#[test]
fn cpp_function_kinds_are_scored() {
    assert_cases(cpp_kinds::CASES);
}
