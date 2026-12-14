mod cpp;
mod csharp;
mod javascript;
mod python;
mod rust;
mod swift;

use super::*;
use crate::syntax::{parse_source, source_language_for_path};
use std::path::Path;

const RELATED: PolynomialSettings = PolynomialSettings {
    degree: 2,
    unrelated: false,
};
const UNRELATED: PolynomialSettings = PolynomialSettings {
    degree: 2,
    unrelated: true,
};

fn found(file: &str, source: &str, settings: PolynomialSettings) -> Vec<PolynomialFinding> {
    let path = Path::new(file);
    let tree = parse_source(path, source).expect("source parses");
    polynomial_findings(
        tree.root_node(),
        source.as_bytes(),
        source_language_for_path(path),
        settings,
    )
}

/// (line, degree) of every finding under the given settings.
fn degrees_with(file: &str, source: &str, settings: PolynomialSettings) -> Vec<(usize, u32)> {
    found(file, source, settings)
        .into_iter()
        .map(|finding| (finding.line, finding.degree))
        .collect()
}

fn degrees(file: &str, source: &str) -> Vec<(usize, u32)> {
    degrees_with(file, source, RELATED)
}

fn reported_text(file: &str, source: &str) -> Vec<String> {
    found(file, source, RELATED)
        .into_iter()
        .map(|finding| {
            source[finding.bytes]
                .lines()
                .next()
                .unwrap_or("")
                .to_string()
        })
        .collect()
}
