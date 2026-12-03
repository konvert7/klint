use crate::config::RuleConfig;
use crate::rules::{ParsedOptions, RuleOptions};
use crate::syntax::PolynomialSettings;
use serde_json::Value;

const DEFAULT_DEGREE: u32 = 2;

pub(crate) struct PolynomialOptions {
    pub settings: PolynomialSettings,
}

pub(in crate::rules) fn polynomial_complexity_options(
    rule: &'static str,
    config: &RuleConfig,
) -> ParsedOptions {
    let (degree, problems) = match config.option("degree").map(parse_degree) {
        None => (DEFAULT_DEGREE, Vec::new()),
        Some(Some(degree)) => (degree, Vec::new()),
        Some(None) => (DEFAULT_DEGREE, vec![invalid_degree_problem(rule, config)]),
    };
    let unrelated = config
        .option("unrelated")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let settings = PolynomialSettings { degree, unrelated };

    ParsedOptions::single(
        config,
        RuleOptions::Polynomial(PolynomialOptions { settings }),
        problems,
    )
}

fn parse_degree(value: &Value) -> Option<u32> {
    value
        .as_u64()
        .filter(|degree| *degree >= u64::from(DEFAULT_DEGREE))
        .map(|degree| u32::try_from(degree).unwrap_or(u32::MAX))
}

fn invalid_degree_problem(rule: &str, config: &RuleConfig) -> String {
    let value = config
        .option("degree")
        .map(Value::to_string)
        .unwrap_or_default();
    format!(
        "Rule \"{rule}\" has degree {value}, which is not an integer of at least 2, so it uses {DEFAULT_DEGREE}."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULE: &str = "polynomial-complexity";

    fn parse(yaml: &str) -> (PolynomialSettings, Vec<String>) {
        let config: RuleConfig = serde_yaml::from_str(yaml).expect("valid rule config");
        let parsed = polynomial_complexity_options(RULE, &config);
        let [scope] = parsed.scopes.as_slice() else {
            panic!("one scope expected");
        };
        let RuleOptions::Polynomial(options) = &scope.options else {
            panic!("polynomial options expected");
        };
        (options.settings, parsed.problems)
    }

    fn settings(degree: u32, unrelated: bool) -> PolynomialSettings {
        PolynomialSettings { degree, unrelated }
    }

    #[test]
    fn bare_severity_is_degree_two_related_only() {
        assert_eq!(parse("warn"), (settings(2, false), vec![]));
    }

    #[test]
    fn degree_and_unrelated_are_read() {
        assert_eq!(
            parse("{degree: 3, unrelated: true}"),
            (settings(3, true), vec![])
        );
    }

    #[test]
    fn degree_one_is_one_problem_and_uses_two() {
        assert_eq!(
            parse("{degree: 1}"),
            (
                settings(2, false),
                vec![
                    "Rule \"polynomial-complexity\" has degree 1, which is not an integer of at least 2, so it uses 2."
                        .to_string()
                ]
            )
        );
    }

    #[test]
    fn string_degree_is_one_problem_naming_the_value() {
        let (parsed, problems) = parse("{degree: \"x\"}");
        assert_eq!(parsed, settings(2, false));
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("degree \"x\""));
    }

    #[test]
    fn huge_degree_is_clamped() {
        assert_eq!(parse("{degree: 4294967296}").0, settings(u32::MAX, false));
    }

    #[test]
    fn non_boolean_unrelated_falls_back_to_false() {
        assert_eq!(parse("{unrelated: \"yes\"}"), (settings(2, false), vec![]));
    }
}
