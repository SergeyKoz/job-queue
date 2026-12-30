use crate::application::import_report::ImportSummary;
use crate::infrastructure::app_config::OutputFormat;

pub fn render_import_summary(
    summary: &ImportSummary,
    output_format: &OutputFormat,
) -> Result<String, serde_json::Error> {
    Ok(match output_format {
        OutputFormat::Text => render_text_summary(summary),
        OutputFormat::Json => serde_json::to_string_pretty(summary)?,
    })
}

fn render_text_summary(summary: &ImportSummary) -> String {
    let mut out = String::new();

    for error in &summary.errors {
        out.push_str(&format!("line {}: {}\n", error.line, error.error));
    }

    out.push('\n');

    out.push_str(&format!(
        "total: {}, valid: {}, invalid: {}, average_priority: {}, max_max_attempts {}\n",
        summary.total,
        summary.valid,
        summary.invalid,
        summary.stat.average_priority,
        summary.stat.max_max_attempts
    ));

    out.push_str("by kind:\n");

    let mut kinds: Vec<_> = summary.stat.by_kind.iter().collect();

    kinds.sort_by_key(|&(kind, _)| kind);

    for (kind, count) in kinds {
        out.push_str(&format!("  {}: {}\n", kind, count));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::import_report::{ErrorSummary, ImportStats};
    use std::collections::BTreeMap;

    #[test]
    fn render_text_summary_test() {
        let summary = ImportSummary {
            total: 5,
            valid: 4,
            invalid: 1,
            stat: ImportStats {
                by_kind: BTreeMap::from([("kind3", 1), ("kind1", 2), ("kind2", 1)]),
                average_priority: 1.1,
                max_max_attempts: 2,
            },
            errors: vec![ErrorSummary {
                line: 3,
                error: "Max Attempts 'many' is not a number".to_string(),
            }],
        };

        let output = render_text_summary(&summary);

        let expected = concat!(
            "line 3: Max Attempts 'many' is not a number\n",
            "\n",
            "total: 5, valid: 4, invalid: 1, average_priority: 1.1, max_max_attempts 2\n",
            "by kind:\n",
            "  kind1: 2\n",
            "  kind2: 1\n",
            "  kind3: 1\n",
        );

        assert_eq!(output, expected);
    }

    #[test]
    fn empty_summary_test() {
        let summary = ImportSummary {
            total: 0,
            valid: 0,
            invalid: 0,
            stat: ImportStats {
                by_kind: BTreeMap::new(),
                average_priority: 0.0,
                max_max_attempts: 0,
            },
            errors: Vec::new(),
        };

        let output = render_text_summary(&summary);

        let expected = concat!(
            "\n",
            "total: 0, valid: 0, invalid: 0, average_priority: 0, max_max_attempts 0\n",
            "by kind:\n",
        );

        assert_eq!(output, expected);
    }
}
