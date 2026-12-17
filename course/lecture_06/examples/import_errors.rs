//! Slide 33. Classify rejected CSV rows and preserve domain errors through From.

use job_queue::job::{NewJob, ValidationError};
use thiserror::Error;

#[derive(Debug, PartialEq, Error)]
enum ImportError {
    #[error("expected 3 fields, found {0}")]
    FieldCount(usize),
    #[error("{field} \"{value}\" cannot be parsed as u8")]
    NotANumber { field: &'static str, value: String },
    #[error(transparent)]
    Invalid(#[from] ValidationError),
}

fn number(field: &'static str, value: &str) -> Result<u8, ImportError> {
    value.parse().map_err(|_| ImportError::NotANumber {
        field,
        value: value.to_string(),
    })
}

fn check_line(line: &str) -> Result<NewJob, ImportError> {
    let fields: Vec<_> = line.split(',').map(str::trim).collect();
    let &[kind, priority, max_attempts] = fields.as_slice() else {
        return Err(ImportError::FieldCount(fields.len()));
    };
    let priority = number("priority", priority)?;
    let max_attempts = number("max_attempts", max_attempts)?;
    let job = NewJob::new(kind, priority, max_attempts)?;
    Ok(job)
}

fn main() {
    let csv = include_str!("../jobs_import_practice.csv");
    for (index, line) in csv.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        if let Err(error) = check_line(line) {
            println!("line {}: {error:?} — {error}", index + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_a_missing_field_bad_text_and_an_invalid_priority() {
        assert_eq!(
            check_line("notification_push,4").unwrap_err(),
            ImportError::FieldCount(2)
        );
        let error = check_line("email_send,high,3").unwrap_err();
        assert_eq!(
            error,
            ImportError::NotANumber {
                field: "priority",
                value: "high".to_string()
            }
        );
        assert_eq!(
            error.to_string(),
            "priority \"high\" cannot be parsed as u8"
        );
        let error = check_line("data_export,11,2").unwrap_err();
        assert_eq!(
            error,
            ImportError::Invalid(ValidationError::PriorityOutOfRange(11))
        );
        assert_eq!(error.to_string(), "priority 11 is out of range 0..=10");
    }
}
