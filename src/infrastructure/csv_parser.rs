use crate::domain::errors::{RowError, RowErrorMessage};
use crate::domain::import::NewJob;
use crate::domain::import::TaskRow;
use std::collections::HashSet;

fn parse_row(index: usize, row: &str) -> Result<TaskRow<'_>, RowError> {
    let fields: Vec<&str> = row.split(',').collect();

    if row.trim().is_empty() {
        return Err(RowError {
            row: index,
            message: RowErrorMessage::EmptyRow,
        });
    }

    if fields.len() != 3 {
        return Err(RowError {
            row: index,
            message: RowErrorMessage::TooFewFields(fields.len()),
        });
    }

    let kind = fields[0].trim();

    if kind.is_empty() {
        return Err(RowError {
            row: index,
            message: RowErrorMessage::EmptyKind,
        });
    }

    let priority = fields[1].trim().parse().map_err(|_| RowError {
        row: index,
        message: RowErrorMessage::PriorityNotNumber(fields[1].to_string()),
    })?;

    let max_attempts = fields[2].trim().parse().map_err(|_| RowError {
        row: index,
        message: RowErrorMessage::MaxAttemptsNotNumber(fields[2].to_string()),
    })?;

    match NewJob::new(kind, priority, max_attempts) {
        Ok(new_job) => Ok(TaskRow { job: new_job }),
        Err(err) => Err(RowError {
            row: index,
            message: RowErrorMessage::Invalid(err),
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
                message: RowErrorMessage::DuplicateRow,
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
    use crate::domain::errors::ValidationError;

    fn task(kind: &str, priority: u8, max_attempts: u8) -> TaskRow<'_> {
        TaskRow {
            job: NewJob::new(kind, priority, max_attempts).unwrap(),
        }
    }

    #[test]
    fn parse_valid_tasks() {
        let (parsed, errors) = parse_tasks("kind1,1,2\nkind1,1,1\nkind2,1,1\nkind3,1,1");

        assert!(errors.is_empty());

        assert_eq!(
            parsed,
            [
                task("kind1", 1, 2),
                task("kind1", 1, 1),
                task("kind2", 1, 1),
                task("kind3", 1, 1)
            ]
        );
    }

    #[test]
    fn parse_invalid_rows() {
        let (parsed, errors) = parse_tasks(
            "kind1,1,1\n\nkind1\nkind1,1\n,1,1\nkind1,_,1\nkind1,1,_\nkind1,-1,1\nkind1,1,-1",
        );

        assert_eq!(parsed, [task("kind1", 1, 1)]);

        assert_eq!(
            errors,
            [
                RowError {
                    row: 2,
                    message: RowErrorMessage::EmptyRow
                },
                RowError {
                    row: 3,
                    message: RowErrorMessage::TooFewFields(1)
                },
                RowError {
                    row: 4,
                    message: RowErrorMessage::TooFewFields(2)
                },
                RowError {
                    row: 5,
                    message: RowErrorMessage::EmptyKind
                },
                RowError {
                    row: 6,
                    message: RowErrorMessage::PriorityNotNumber("_".to_string())
                },
                RowError {
                    row: 7,
                    message: RowErrorMessage::MaxAttemptsNotNumber("_".to_string())
                },
                RowError {
                    row: 8,
                    message: RowErrorMessage::PriorityNotNumber("-1".to_string())
                },
                RowError {
                    row: 9,
                    message: RowErrorMessage::MaxAttemptsNotNumber("-1".to_string())
                },
            ]
        );
    }

    #[test]
    fn parse_rows_failing_validation() {
        let (parsed, errors) = parse_tasks("kind1,11,1\nkind1,1,0\nkind1,256,1\nkind1,1,256");

        assert!(parsed.is_empty());

        assert_eq!(
            errors,
            [
                RowError {
                    row: 1,
                    message: RowErrorMessage::Invalid(ValidationError::PriorityOutOfRange(11))
                },
                RowError {
                    row: 2,
                    message: RowErrorMessage::Invalid(ValidationError::AttemptsOutOfRange(0))
                },
                RowError {
                    row: 3,
                    message: RowErrorMessage::PriorityNotNumber("256".to_string())
                },
                RowError {
                    row: 4,
                    message: RowErrorMessage::MaxAttemptsNotNumber("256".to_string())
                },
            ]
        );
    }

    #[test]
    fn whitespace_only_row_is_empty() {
        let (_, errors) = parse_tasks("   ");

        assert_eq!(
            errors,
            [RowError {
                row: 1,
                message: RowErrorMessage::EmptyRow
            }]
        );
    }

    #[test]
    fn filter_doubles() {
        let (parsed, errors) = parse_tasks("kind1,1,1\nkind1,1,1");

        assert_eq!(parsed, [task("kind1", 1, 1)]);

        assert_eq!(
            errors,
            [RowError {
                row: 2,
                message: RowErrorMessage::DuplicateRow
            }]
        );
    }
}
