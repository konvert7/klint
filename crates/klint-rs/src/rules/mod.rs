mod blank_lines;
mod builtin;
mod complexity;
mod docs;
mod experimental;
mod function_length;
mod naming;
mod polynomial;
mod scope;
mod sonar;
mod thresholds;

use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

use crate::config::RuleConfig;
use crate::engine::{NodeIndex, Wants};
use crate::files::relative_path;
use crate::output::{Span, Violation};
use crate::syntax::SourceLanguage;
pub(crate) use docs::{RULE_DOCS, v1_options_schema};
use scope::{FileScope, covering_scope};
pub(crate) use thresholds::{
    Level, ThresholdSpec, accepts_list_form, effective_severity, old_form_message, threshold_spec,
    uses_old_threshold_form,
};

pub(crate) enum RuleOptions {
    None,
    BlankLines(blank_lines::BlankLineOptions),
    CognitiveComplexity(complexity::ComplexityOptions),
    FunctionLength(function_length::FunctionLengthOptions),
    Polynomial(polynomial::PolynomialOptions),
}

pub(crate) struct ScopedOptions {
    pub include: Option<Vec<String>>,
    pub options: RuleOptions,
}

pub(crate) struct ParsedOptions {
    pub scopes: Vec<ScopedOptions>,
    pub problems: Vec<String>,
}

impl ParsedOptions {
    pub(crate) fn single(
        config: &RuleConfig,
        options: RuleOptions,
        problems: Vec<String>,
    ) -> ParsedOptions {
        let scope = ScopedOptions {
            include: config.include().map(<[String]>::to_vec),
            options,
        };
        ParsedOptions {
            scopes: vec![scope],
            problems,
        }
    }
}

type RuleOptionsParser = fn(&'static str, &RuleConfig) -> ParsedOptions;

#[derive(Clone, Copy)]
struct RuleSpec {
    name: &'static str,
    check: RuleCheck,
    wants: RuleWants,
    scope: FileScope,
    options: RuleOptionsParser,
}

impl RuleSpec {
    const fn javascript(name: &'static str, check: RuleCheck, wants: RuleWants) -> Self {
        Self {
            name,
            check,
            wants,
            scope: FileScope::JavaScriptLike,
            options: no_options,
        }
    }
}

fn no_options(_rule: &'static str, config: &RuleConfig) -> ParsedOptions {
    ParsedOptions::single(config, RuleOptions::None, Vec::new())
}

pub(crate) fn rule_option_problems(name: &str, config: &RuleConfig) -> Vec<String> {
    CHECKS
        .iter()
        .chain(EXPERIMENTAL_CHECKS)
        .find(|spec| spec.name == name)
        .map(|spec| (spec.options)(spec.name, config).problems)
        .unwrap_or_default()
}

/// One file's indexed nodes, handed to every rule that applies to it. Rules
/// read the buckets they care about instead of each walking the tree.
#[derive(Clone, Copy)]
pub(crate) struct RuleScan<'a> {
    pub index: &'a NodeIndex<'a>,
    pub source: &'a [u8],
    pub content: &'a str,
    pub language: SourceLanguage,
    pub options: &'a RuleOptions,
}

/// What a rule has to say about one scanned record. The file, rule id, and
/// severity are the same for every record a check produces, so [`RulePass::scan`]
/// fills those in.
pub(super) struct Report {
    pub line: usize,
    pub message: String,
    pub fix: Option<serde_json::Value>,
    pub level: Option<Level>,
    pub bytes: Option<Range<usize>>,
}

type RuleCheck = fn(RuleScan<'_>) -> Vec<Report>;

/// Which node buckets a rule reads, folded into the walk's [`Wants`].
type RuleWants = fn(&mut Wants);

/// Every rule the Rust engine supports, in the order their violations are
/// emitted.
const CHECKS: &[RuleSpec] = &[
    RuleSpec::javascript("no-string-match", builtin::run_no_string_match, |wants| {
        wants.calls = true;
    }),
    RuleSpec::javascript(
        "no-nested-template-literals",
        builtin::run_no_nested_template_literals,
        |wants| wants.templates = true,
    ),
    RuleSpec::javascript(
        "no-consecutive-array-push",
        builtin::run_no_consecutive_array_push,
        |wants| wants.containers = true,
    ),
    RuleSpec::javascript(
        "no-unguarded-json-parse",
        builtin::run_no_unguarded_json_parse,
        |wants| {
            wants.calls = true;
            wants.inside_try = true;
        },
    ),
    RuleSpec::javascript(
        "no-async-predicate",
        builtin::run_no_async_predicate,
        |wants| wants.calls = true,
    ),
    RuleSpec::javascript("no-sync-in-async", builtin::run_no_sync_in_async, |wants| {
        wants.calls = true;
        wants.in_async = true;
    }),
    RuleSpec::javascript(
        "sonar/no-single-char-class",
        sonar::run_sonar_no_single_char_class,
        |wants| wants.regexes = true,
    ),
    RuleSpec::javascript("sonar/prefer-at", sonar::run_sonar_prefer_at, |wants| {
        wants.subscripts = true
    }),
    RuleSpec::javascript(
        "sonar/prefer-string-replaceall",
        sonar::run_sonar_prefer_string_replaceall,
        |wants| wants.calls = true,
    ),
    RuleSpec::javascript(
        "sonar/prefer-string-raw",
        sonar::run_sonar_prefer_string_raw,
        |wants| wants.strings = true,
    ),
    RuleSpec::javascript(
        "sonar/prefer-string-raw-regexp",
        sonar::run_sonar_prefer_string_raw_regexp,
        |wants| wants.new_expressions = true,
    ),
    RuleSpec::javascript(
        "sonar/prefer-nullish-coalescing-assign",
        sonar::run_sonar_prefer_nullish_coalescing_assign,
        |wants| wants.if_statements = true,
    ),
    RuleSpec {
        name: "blank-line-before-control-flow",
        check: blank_lines::run_blank_line_before_control_flow,
        wants: |wants| wants.statement_blocks = true,
        scope: FileScope::AnySource,
        options: blank_lines::blank_line_options,
    },
    RuleSpec {
        name: "blank-line-after-block",
        check: blank_lines::run_blank_line_after_block,
        wants: |wants| wants.statement_blocks = true,
        scope: FileScope::AnySource,
        options: blank_lines::blank_line_options,
    },
    RuleSpec {
        name: "cognitive-complexity",
        check: complexity::run_cognitive_complexity,
        wants: |wants| wants.functions = true,
        scope: FileScope::AnySource,
        options: complexity::cognitive_complexity_options,
    },
    RuleSpec {
        name: "function-length",
        check: function_length::run_function_length,
        wants: |wants| wants.function_lengths = true,
        scope: FileScope::AnySource,
        options: function_length::function_length_options,
    },
    RuleSpec {
        name: "naming-convention",
        check: naming::run_naming_convention,
        wants: |wants| wants.declarations = true,
        scope: FileScope::AnySource,
        options: no_options,
    },
];

/// Opt-in rules that run only when listed under `rules.experimental`.
const EXPERIMENTAL_CHECKS: &[RuleSpec] = &[
    RuleSpec::javascript(
        "no-date-equality",
        experimental::run_no_date_equality,
        |wants| {
            wants.binary_expressions = true;
            wants.identifiers = true;
        },
    ),
    RuleSpec::javascript(
        "no-floating-promise",
        experimental::run_no_floating_promise,
        |wants| {
            wants.expression_statements = true;
            wants.identifiers = true;
        },
    ),
    RuleSpec {
        name: "polynomial-complexity",
        check: polynomial::run_polynomial_complexity,
        wants: |wants| wants.tree = true,
        scope: FileScope::AnySource,
        options: polynomial::polynomial_complexity_options,
    },
];

/// A configured rule bound to the files it applies to. `applies` is indexed by
/// position in the engine's global file list, so per-file applicability is a
/// lookup rather than a glob match.
pub(crate) struct RulePass {
    rule: &'static str,
    check: RuleCheck,
    wants: RuleWants,
    severity: String,
    applies: Vec<Option<usize>>,
    options: Vec<RuleOptions>,
}

impl RulePass {
    pub(crate) fn covers(&self, file_index: usize) -> bool {
        self.scope_index(file_index).is_some()
    }

    pub(crate) fn options_for(&self, file_index: usize) -> Option<&RuleOptions> {
        self.options.get(self.scope_index(file_index)?)
    }

    fn scope_index(&self, file_index: usize) -> Option<usize> {
        self.applies.get(file_index).copied().flatten()
    }

    pub(crate) fn scan(&self, file: &Path, root: &Path, scan: RuleScan<'_>) -> Vec<Violation> {
        (self.check)(scan)
            .into_iter()
            .map(|report| Violation {
                file: relative_path(root, file),
                line: report.line,
                rule: self.rule.to_string(),
                message: report.message,
                severity: report
                    .level
                    .map_or_else(|| self.severity.clone(), |level| level.as_str().to_string()),
                fix: report.fix,
                span: report
                    .bytes
                    .and_then(|bytes| Span::within(scan.content, bytes)),
            })
            .collect()
    }
}

/// The configured rules in [`CHECKS`] order, each carrying the files it covers.
pub(crate) fn is_supported_rule(name: &str) -> bool {
    CHECKS.iter().any(|spec| spec.name == name)
}

const LAYOUT_ONLY_FIXES: &[&str] = &["blank-line-before-control-flow", "blank-line-after-block"];

pub(crate) fn has_safe_fix(name: &str) -> bool {
    LAYOUT_ONLY_FIXES.contains(&name)
}

pub(crate) fn is_experimental_rule(name: &str) -> bool {
    EXPERIMENTAL_CHECKS.iter().any(|spec| spec.name == name)
}

pub(crate) fn plan_rule_passes(
    rules: &BTreeMap<String, RuleConfig>,
    experimental: &BTreeMap<String, RuleConfig>,
    files: &[PathBuf],
    root: &Path,
) -> Vec<RulePass> {
    let mut passes = plan_group(CHECKS, rules, files, root);
    passes.extend(plan_group(EXPERIMENTAL_CHECKS, experimental, files, root));
    passes
}

fn plan_group(
    specs: &[RuleSpec],
    configs: &BTreeMap<String, RuleConfig>,
    files: &[PathBuf],
    root: &Path,
) -> Vec<RulePass> {
    specs
        .iter()
        .filter_map(|spec| plan_pass(spec, configs.get(spec.name)?, files, root))
        .collect()
}

fn plan_pass(
    spec: &RuleSpec,
    config: &RuleConfig,
    files: &[PathBuf],
    root: &Path,
) -> Option<RulePass> {
    let severity = effective_severity(spec.name, config);
    if severity == "off" {
        return None;
    }

    let parsed = (spec.options)(spec.name, config);
    let includes = parsed
        .scopes
        .iter()
        .map(|scope| scope.include.as_deref())
        .collect::<Vec<_>>();
    let applies = files
        .iter()
        .map(|file| covering_scope(spec.scope, &includes, root, file))
        .collect();
    let options = parsed
        .scopes
        .into_iter()
        .map(|scope| scope.options)
        .collect();

    Some(RulePass {
        rule: spec.name,
        check: spec.check,
        wants: spec.wants,
        severity: severity.to_string(),
        applies,
        options,
    })
}

/// The union of every configured rule's bucket needs, so the walk fills only
/// what something will read.
pub(crate) fn rule_wants(passes: &[RulePass]) -> Wants {
    let mut wants = Wants::default();

    for pass in passes {
        (pass.wants)(&mut wants);
    }

    wants
}

fn line_fix(
    content: &str,
    start_row: usize,
    end_row: usize,
    start_byte: usize,
    end_byte: usize,
    replacement: &str,
) -> Option<serde_json::Value> {
    let lines_start = line_start_byte(content, start_byte);
    let lines_end = line_end_byte(content, end_byte);
    let mut lines = content.get(lines_start..lines_end)?.to_string();
    lines.replace_range(
        (start_byte - lines_start)..(end_byte - lines_start),
        replacement,
    );

    Some(serde_json::json!({
        "startLine": start_row + 1,
        "endLine": end_row + 1,
        "replacement": lines,
    }))
}

fn single_line_fix(
    content: &str,
    start_row: usize,
    end_row: usize,
    start_byte: usize,
    end_byte: usize,
    replacement: &str,
) -> Option<serde_json::Value> {
    if start_row != end_row {
        return None;
    }

    line_fix(
        content,
        start_row,
        end_row,
        start_byte,
        end_byte,
        replacement,
    )
}

fn line_start_byte(content: &str, byte: usize) -> usize {
    content[..byte].rfind('\n').map_or(0, |index| index + 1)
}

fn line_end_byte(content: &str, byte: usize) -> usize {
    content[byte..]
        .find('\n')
        .map_or(content.len(), |index| byte + index)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule_config(yaml: &str) -> RuleConfig {
        serde_yaml::from_str(yaml).expect("valid rule config")
    }

    #[test]
    fn option_problems_are_empty_for_another_rule_with_a_non_array_value() {
        assert!(
            rule_option_problems("no-string-match", &rule_config("{statements: 5}")).is_empty()
        );
    }

    #[test]
    fn option_problems_are_empty_for_an_unknown_rule() {
        assert!(rule_option_problems("unknown-rule", &rule_config("error")).is_empty());
    }

    #[test]
    fn unknown_statement_keyword_is_one_option_problem() {
        assert_eq!(
            rule_option_problems(
                "blank-line-before-control-flow",
                &rule_config("{statements: [bogus]}")
            )
            .len(),
            1
        );
    }

    #[test]
    fn a_pass_covers_only_the_files_its_include_matches() {
        let root = Path::new("/repo");
        let files = vec![root.join("src/a.ts"), root.join("scripts/b.ts")];
        let rules = BTreeMap::from([(
            "no-string-match".to_string(),
            rule_config("{severity: error, include: [\"src/**\"]}"),
        )]);

        let passes = plan_rule_passes(&rules, &BTreeMap::new(), &files, root);

        assert_eq!(passes.len(), 1);
        assert!(passes[0].covers(0));
        assert!(!passes[0].covers(1));
    }
}
