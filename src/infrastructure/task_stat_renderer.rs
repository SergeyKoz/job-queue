use crate::domain::errors::RowError;
use crate::domain::import::ImportStats;

pub fn render_tasks_stat(
    ImportStats {
        task_stat,
        average_priority,
        max_max_attempts,
    }: &ImportStats,
    parse_errors: &[RowError],
) -> String {
    let mut out = String::new();

    for error in parse_errors {
        out.push_str(&format!("line {}: {}\n", error.row, error.message));
    }

    out.push('\n');

    let valid: u32 = task_stat.values().sum();
    let invalid = parse_errors.len();

    out.push_str(&format!(
        "total: {}, valid: {}, invalid: {}, average_priority: {}, max_max_attempts {}\n",
        valid + invalid as u32,
        valid,
        invalid,
        average_priority,
        max_max_attempts
    ));

    out.push_str("by kind:\n");

    let mut kinds: Vec<_> = task_stat.iter().collect();

    kinds.sort_by_key(|&(kind, _)| kind);

    for (kind, count) in kinds {
        out.push_str(&format!("  {}: {}\n", kind, count));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::errors::RowErrorMessage;
    use crate::domain::import::ImportStats;
    use std::collections::HashMap;

    #[test]
    fn render_tasks_stat_test() {
        let task_stat = ImportStats {
            task_stat: HashMap::from([("kind3", 1), ("kind1", 2), ("kind2", 1)]),
            average_priority: 1.1,
            max_max_attempts: 2,
        };

        let parse_errors = vec![
            RowError {
                row: 2,
                message: RowErrorMessage::EmptyRow,
            },
            RowError {
                row: 3,
                message: RowErrorMessage::MaxAttemptsNotNumber("many".to_string()),
            },
        ];

        let output = render_tasks_stat(&task_stat, &parse_errors);

        let expected = concat!(
            "line 2: Row is empty\n",
            "line 3: Max Attempts 'many' is not a number\n",
            "\n",
            "total: 6, valid: 4, invalid: 2, average_priority: 1.1, max_max_attempts 2\n",
            "by kind:\n",
            "  kind1: 2\n",
            "  kind2: 1\n",
            "  kind3: 1\n",
        );

        assert_eq!(output, expected);
    }

    #[test]
    fn empty_stat_test() {
        let task_stat = ImportStats {
            task_stat: HashMap::new(),
            average_priority: 0.0,
            max_max_attempts: 0,
        };
        let parse_errors: Vec<RowError> = Vec::new();
        let output = render_tasks_stat(&task_stat, &parse_errors);

        let expected = concat!(
            "\n",
            "total: 0, valid: 0, invalid: 0, average_priority: 0, max_max_attempts 0\n",
            "by kind:\n",
        );

        assert_eq!(output, expected);
    }
}
