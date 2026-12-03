mod options;
mod schema_shapes;

pub(crate) use options::PolynomialOptions;
pub(super) use options::polynomial_complexity_options;
pub(super) use schema_shapes::polynomial_complexity_schema;

use super::{Report, RuleOptions, RuleScan};
use crate::syntax::{PolynomialFinding, polynomial_findings};

pub(super) fn run_polynomial_complexity(scan: RuleScan<'_>) -> Vec<Report> {
    let RuleOptions::Polynomial(options) = scan.options else {
        return Vec::new();
    };

    let Some(root) = scan.index.root.filter(|_| !scan.index.has_syntax_error) else {
        return Vec::new();
    };

    polynomial_findings(root, scan.source, scan.language, options.settings)
        .into_iter()
        .map(|finding| Report {
            line: finding.line,
            message: polynomial_message(&finding),
            fix: None,
            level: None,
            bytes: Some(finding.bytes),
        })
        .collect()
}

fn polynomial_message(finding: &PolynomialFinding) -> String {
    let degree = finding.degree;
    format!(
        "This loop nest is O(n^{degree}) over {} ({degree} nested passes) — index it with a Set/Map or sort once.",
        inputs_phrase(&finding.inputs)
    )
}

fn inputs_phrase(inputs: &[String]) -> String {
    let quoted: Vec<String> = inputs.iter().map(|input| format!("`{input}`")).collect();

    match quoted.as_slice() {
        [] => "one input".to_string(),
        [only] => only.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(degree: u32, inputs: &[&str]) -> PolynomialFinding {
        PolynomialFinding {
            line: 1,
            bytes: 0..1,
            degree,
            inputs: inputs.iter().map(|input| (*input).to_string()).collect(),
        }
    }

    #[test]
    fn message_names_the_degree_and_the_input() {
        assert_eq!(
            polynomial_message(&finding(3, &["items"])),
            "This loop nest is O(n^3) over `items` (3 nested passes) — index it with a Set/Map or sort once."
        );
    }

    #[test]
    fn message_lists_unrelated_inputs() {
        assert!(
            polynomial_message(&finding(3, &["a", "b", "c"])).contains("over `a`, `b` and `c` (")
        );
    }

    #[test]
    fn message_without_a_named_input_says_one_input() {
        assert!(polynomial_message(&finding(2, &[])).contains("over one input ("));
    }
}
