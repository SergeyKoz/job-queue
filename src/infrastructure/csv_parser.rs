use crate::domain::import::NewJob;
use crate::domain::import::RowError;
use crate::domain::import::TaskRow;
use std::collections::HashSet;

fn parse_row(index: usize, row: &str) -> Result<TaskRow<'_>, RowError> {
    let fields: Vec<&str> = row.split(',').collect();

    if row.trim().is_empty() {
        return Err(RowError {
            row: index,
            message: "Empty row".to_string(),
        });
    }

    if fields.len() < 3 {
        return Err(RowError {
            row: index,
            message: format!("Expected 3 fields, found {}", fields.len()),
        });
    }

    let kind = fields[0].trim();

    if kind.is_empty() {
        return Err(RowError {
            row: index,
            message: "Kind cannot be empty".to_string(),
        });
    }

    let priority = fields[1].trim().parse().map_err(|_| RowError {
        row: index,
        message: format!("Priority '{}' is not a number", fields[1]),
    })?;

    let max_attempts = fields[2].trim().parse().map_err(|_| RowError {
        row: index,
        message: format!("Max_attempts '{}' is not a number", fields[2]),
    })?;

    match NewJob::new(kind, priority, max_attempts) {
        Ok(new_job) => Ok(TaskRow { job: new_job }),
        Err(err) => Err(RowError {
            row: index,
            message: err.to_string(),
        }),
    }
}

pub fn parse_tasks(content: &str) -> (Vec<TaskRow<'_>>, Vec<RowError>) {
    let mut tasks = Vec::new();
    let mut parse_errors = Vec::new();
    let mut exist_rows = HashSet::new();

    for (index, row) in content.lines().enumerate() {
        if !exist_rows.insert(row) {
            parse_errors.push(RowError {
                row: index + 1,
                message: "Row already exists".to_string(),
            });

            continue;
        }

        match parse_row(index + 1, row) {
            Ok(task) => tasks.push(task),
            Err(error) => parse_errors.push(error),
        }
    }

    (tasks, parse_errors)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::import::Priority;

    #[test]
    fn parse_valid_tasks() {
        let (parsed, errors) = parse_tasks("kind1,1,2\nkind1,1,1\nkind2,1,1\nkind3,1,1");

        assert!(errors.is_empty());

        assert_eq!(
            parsed,
            [
                TaskRow {
                    job: NewJob {
                        kind: "kind1",
                        priority: Priority::new(1).expect("Test err"),
                        max_attempts: 2,
                    }
                },
                TaskRow {
                    job: NewJob {
                        kind: "kind1",
                        priority: Priority::new(1).expect("Test err"),
                        max_attempts: 1,
                    }
                },
                TaskRow {
                    job: NewJob {
                        kind: "kind2",
                        priority: Priority::new(1).expect("Test err"),
                        max_attempts: 1,
                    }
                },
                TaskRow {
                    job: NewJob {
                        kind: "kind3",
                        priority: Priority::new(1).expect("Test err"),
                        max_attempts: 1,
                    }
                }
            ]
        );
    }

    #[test]
    fn parse_invalid_rows() {
        let (parsed, errors) = parse_tasks(
            "kind1,1,1\n\nkind1\nkind1,1\n,1,1\nkind1,_,1\nkind1,1,_\nkind1,-1,1\nkind1,1,-1",
        );

        assert_eq!(
            parsed,
            [TaskRow {
                job: NewJob {
                    kind: "kind1",
                    priority: Priority::new(1).expect("Test err"),
                    max_attempts: 1,
                }
            }]
        );

        assert_eq!(
            errors,
            [
                RowError {
                    row: 2,
                    message: String::from("Empty row")
                },
                RowError {
                    row: 3,
                    message: String::from("Expected 3 fields, found 1")
                },
                RowError {
                    row: 4,
                    message: String::from("Expected 3 fields, found 2")
                },
                RowError {
                    row: 5,
                    message: String::from("Kind cannot be empty")
                },
                RowError {
                    row: 6,
                    message: String::from("Priority '_' is not a number")
                },
                RowError {
                    row: 7,
                    message: String::from("Max_attempts '_' is not a number")
                },
                RowError {
                    row: 8,
                    message: String::from("Priority '-1' is not a number")
                },
                RowError {
                    row: 9,
                    message: String::from("Max_attempts '-1' is not a number")
                },
            ]
        );
    }

    #[test]
    fn filter_doubles() {
        let (parsed, errors) = parse_tasks("kind1,1,1\nkind1,1,1");

        assert_eq!(
            parsed,
            [TaskRow {
                job: NewJob {
                    kind: "kind1",
                    priority: Priority::new(1).expect("Test err"),
                    max_attempts: 1,
                }
            }]
        );

        assert_eq!(
            errors,
            [RowError {
                row: 2,
                message: String::from("Row already exists")
            }]
        );
    }
}
