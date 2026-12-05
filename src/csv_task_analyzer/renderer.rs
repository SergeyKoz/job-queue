use super::RowError;
use std::collections::HashMap;

pub fn render_tasks_stat(task_stat: &HashMap<String, u32>, parse_errors: &Vec<RowError>) -> String {
    let mut out = String::new();

    for error in parse_errors {
        out.push_str(&format!("line {}: {}\n", error.row, error.message));
    }

    out.push('\n');

    let valid: u32 = task_stat.values().sum();
    let invalid = parse_errors.len();

    out.push_str(&format!(
        "total: {}, valid: {}, invalid: {}\n",
        valid + invalid as u32,
        valid,
        invalid
    ));

    out.push_str("by kind:\n");

    let mut kinds: Vec<&String> = task_stat.keys().collect();
    kinds.sort();

    for kind in kinds {
        out.push_str(&format!("  {}: {}\n", kind, task_stat[kind]));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_tasks_stat_test() {
        let task_stat = HashMap::from([
            ("kind3".to_string(), 1),
            ("kind1".to_string(), 2),
            ("kind2".to_string(), 1),
        ]);

        let parse_errors = vec![
            RowError {
                row: 2,
                message: "Empty row".to_string(),
            },
            RowError {
                row: 3,
                message: "Max_attempts 'many' is not a number".to_string(),
            },
        ];

        let output = render_tasks_stat(&task_stat, &parse_errors);

        let expected = concat!(
            "line 2: Empty row\n",
            "line 3: Max_attempts 'many' is not a number\n",
            "\n",
            "total: 6, valid: 4, invalid: 2\n",
            "by kind:\n",
            "  kind1: 2\n",
            "  kind2: 1\n",
            "  kind3: 1\n",
        );

        assert_eq!(output, expected);
    }

    #[test]
    fn empty_stat_test() {
        let task_stat = HashMap::new();
        let parse_errors: Vec<RowError> = Vec::new();

        let output = render_tasks_stat(&task_stat, &parse_errors);

        let expected = concat!("\n", "total: 0, valid: 0, invalid: 0\n", "by kind:\n",);

        assert_eq!(output, expected);
    }
}
