mod arch;
mod config;
mod config_check;
mod config_keys;
mod config_shape;
mod engine;
mod files;
mod fix;
mod migrate;
mod output;
mod plugins;
mod rules;
mod schema;
mod skill;
mod stats;
pub mod syntax;
mod unsupported;
mod version;

use config::{RawConfig, RuleConfig};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use arch::{ArchPlan, Reach};
use config::{find_config, read_config, resolve_root};
use config_check::{config_advisories, has_valid_severity};
#[doc(hidden)]
pub use config_keys::config_key_paths;
use config_shape::resolve_rules;
use engine::run_engine;
use files::{project_paths, read_files, resolve_files};
pub use fix::FixScope;
pub use fix::MAX_FIX_PASSES;
use fix::{Originals, apply_fixes, fix_until_stable, has_fixes};
pub use migrate::{MigrateOptions, MigrateOutcome, NewlyRunning, migrate};
pub use output::{JsonOutput, Span, Summary, Violation, fix_hint};
use rules::plan_rule_passes;
pub use schema::config_schema;
pub use skill::install::{InstallRequest, install_skill};
use skill::skill_advisories;
pub use skill::{known_agent_names, known_agents};
pub use stats::{RunSource, record_run, stats_report};
use unsupported::unsupported_rule_advisories;
pub use version::reported_version;
use version::schema_version_advisory;

#[derive(Debug)]
pub struct RunOptions {
    pub config_dir: PathBuf,
}

#[derive(Debug)]
pub struct FixOutcome {
    pub applied: usize,
    pub remaining: JsonOutput,
    pub stopped_at_pass_limit: bool,
}

pub(crate) struct Linted {
    pub(crate) root: PathBuf,
    pub(crate) findings: Vec<Violation>,
    pub(crate) advisories: Vec<Violation>,
}

pub(crate) struct LoadedConfig {
    pub(crate) path: PathBuf,
    pub(crate) raw: RawConfig,
}

pub fn run(options: RunOptions) -> Result<JsonOutput, String> {
    let Linted {
        mut findings,
        advisories,
        ..
    } = lint(&options)?;
    findings.extend(advisories);
    Ok(output::output_from_violations(findings))
}

pub fn fix(options: RunOptions) -> Result<FixOutcome, String> {
    fix_within(options, &FixScope::default())
}

pub fn fix_within(options: RunOptions, scope: &FixScope) -> Result<FixOutcome, String> {
    let mut originals = Originals::default();
    let passes = match fix_until_stable(
        || lint(&options),
        |linted| apply_fixes(&linted.findings, &linted.root, scope, &mut originals),
        |linted| has_fixes(&linted.findings, &linted.root, scope),
    ) {
        Ok(passes) => passes,
        Err(error) => return Err(originals.restore_after(error)),
    };
    Ok(FixOutcome {
        applied: passes.applied,
        remaining: output::output_from_violations(passes.last.findings),
        stopped_at_pass_limit: !passes.converged,
    })
}

fn lint(options: &RunOptions) -> Result<Linted, String> {
    lint_loaded(&options.config_dir, load_config(&options.config_dir)?)
}

pub(crate) fn load_config(config_dir: &Path) -> Result<LoadedConfig, String> {
    let path = find_config(config_dir)?;
    let raw = read_config(&path)?;
    Ok(LoadedConfig { path, raw })
}

pub(crate) fn lint_loaded(config_dir: &Path, loaded: LoadedConfig) -> Result<Linted, String> {
    let LoadedConfig {
        path: config_path,
        raw,
    } = loaded;
    let root = resolve_root(config_dir, raw.root.as_deref());

    let files = project_files(&raw, &root)?;
    let contents = read_files(&files)?;
    let mut resolved = resolve_rules(&raw).map_err(|err| err.into_message(&config_path))?;
    let config_warnings = config_advisories(&resolved, &config_path);
    let rules: BTreeMap<String, RuleConfig> = std::mem::take(&mut resolved.rules)
        .into_iter()
        .filter(|(name, config)| has_valid_severity(name, config))
        .collect();
    let experimental: BTreeMap<String, RuleConfig> = std::mem::take(&mut resolved.experimental)
        .into_iter()
        .filter(|(name, config)| has_valid_severity(name, config))
        .collect();

    let rule_passes = plan_rule_passes(&rules, &experimental, &files, &root);
    let arch_plan = raw
        .arch
        .as_ref()
        .map(|arch| ArchPlan::build(arch, &files, &root));

    let mut findings = run_engine(&rule_passes, arch_plan.as_ref(), &files, &contents, &root);
    findings.extend(path_findings(&raw, &root, &config_path));
    let mut advisories: Vec<Violation> =
        schema_version_advisory(raw.schema.as_deref(), &config_path)
            .into_iter()
            .collect();
    advisories.extend(unsupported_rule_advisories(
        &rules,
        &resolved,
        &config_path,
        config_dir,
    ));
    advisories.extend(config_warnings);
    advisories.extend(contradictions(&raw, &root, &config_path));
    advisories.extend(skill_advisories(config_dir));

    Ok(Linted {
        root,
        findings,
        advisories,
    })
}

fn path_findings(raw: &RawConfig, root: &Path, config_path: &Path) -> Vec<Violation> {
    let Some(arch) = raw.arch.as_ref().filter(|arch| arch.has_path_rules()) else {
        return Vec::new();
    };
    let paths = project_paths(
        root,
        &include_patterns(raw),
        raw.respect_gitignore.unwrap_or(true),
    );

    arch.path_violations(root, &paths, config_path)
}

fn contradictions(raw: &RawConfig, root: &Path, config_path: &Path) -> Vec<Violation> {
    let Some(arch) = raw.arch.as_ref() else {
        return Vec::new();
    };
    let include = include_patterns(raw);
    let reach = Reach {
        root,
        include: &include,
        respect_gitignore: raw.respect_gitignore.unwrap_or(true),
    };

    arch.contradictions(&reach, config_path)
}

fn include_patterns(raw: &RawConfig) -> Vec<String> {
    raw.include.clone().unwrap_or_else(|| vec![".".to_string()])
}

fn project_files(raw: &RawConfig, root: &Path) -> Result<Vec<PathBuf>, String> {
    let include = include_patterns(raw);
    let text_globs = raw
        .arch
        .as_ref()
        .map(|arch| arch.text_file_globs(root))
        .unwrap_or_default();

    resolve_files(
        root,
        &include,
        raw.respect_gitignore.unwrap_or(true),
        &text_globs,
    )
}

pub fn empty_output() -> JsonOutput {
    output::output_from_violations(Vec::new())
}
