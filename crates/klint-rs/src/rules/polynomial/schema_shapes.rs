use crate::config::Severity;
use schemars::{JsonSchema, Schema, SchemaGenerator};

#[derive(JsonSchema)]
#[serde(untagged)]
#[allow(dead_code)]
enum PolynomialComplexityConfig {
    Severity(Severity),
    #[schemars(
        extend("additionalProperties" = false),
        description = "Rule options object. Omit severity to default to \"error\". Add include to scope the rule to specific files."
    )]
    Options {
        severity: Option<Severity>,
        #[schemars(
            description = "Glob patterns scoping this rule to a subset of files. Prefix with ! to exclude. Example: [\"src/hooks/**\", \"!src/hooks/scripts/**\"]"
        )]
        include: Option<Vec<String>>,
        #[schemars(
            range(min = 2),
            extend("default" = 2),
            description = "Lowest polynomial degree to report: 2 reports n^2 and above, 3 only n^3 and above. An integer of at least 2. Defaults to 2."
        )]
        degree: Option<u32>,
        #[schemars(
            description = "Also count loops over unrelated or unknown collections (n·m, while loops) toward the degree. Defaults to false: only loops over the same or a related collection count."
        )]
        unrelated: Option<bool>,
    },
}

pub(crate) fn polynomial_complexity_schema(generator: &mut SchemaGenerator) -> Schema {
    generator.subschema_for::<PolynomialComplexityConfig>()
}
