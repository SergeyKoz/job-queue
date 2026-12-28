use crate::domain::jobs::JobId;
use std::sync::PoisonError;
use thiserror::Error;

#[derive(PartialEq, Debug, Error)]
#[error("line {row}: {message}")]
pub struct RowError {
    pub row: usize,
    #[source]
    pub message: RowErrorMessage,
}

#[derive(PartialEq, Debug, Error)]
pub enum RowErrorMessage {
    #[error("Expected 3 fields, found {0}")]
    TooFewFields(usize),
    #[error("Kind cannot be empty")]
    EmptyKind,
    #[error("Priority '{0}' is not a number")]
    PriorityNotNumber(String),
    #[error("Max Attempts '{0}' is not a number")]
    MaxAttemptsNotNumber(String),
    #[error(transparent)]
    Invalid(#[from] ValidationError),
}

#[derive(PartialEq, Debug, Error)]
pub enum ValidationError {
    #[error("kind must not be empty")]
    EmptyKind,
    #[error("priority {0} is out of range 0..=10")]
    PriorityOutOfRange(u8),
    #[error("max_attempts {0} is out of range 1..=255")]
    AttemptsOutOfRange(u8),
}

#[derive(PartialEq, Debug, Error)]
#[error("cannot {action} from {from}")]
pub struct TransitionError {
    pub action: &'static str,
    pub from: &'static str,
}

#[derive(Debug, PartialEq, Error)]
pub enum RepoError {
    #[error("job {0} not found")]
    NotFound(JobId),
    #[error("job {0} already exists")]
    AlreadyExists(JobId),
    #[error("job {0} was modified concurrently")]
    Conflict(JobId),
    #[allow(dead_code)]
    #[error("repo {0} is unavailable")]
    Unavailable(String),
}

impl<T> From<PoisonError<T>> for RepoError {
    fn from(error: PoisonError<T>) -> Self {
        RepoError::Unavailable(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn validation_error_messages() {
        assert_eq!(
            ValidationError::EmptyKind.to_string(),
            "kind must not be empty"
        );
        assert_eq!(
            ValidationError::PriorityOutOfRange(11).to_string(),
            "priority 11 is out of range 0..=10"
        );
        assert_eq!(
            ValidationError::AttemptsOutOfRange(0).to_string(),
            "max_attempts 0 is out of range 1..=255"
        );
    }

    #[test]
    fn row_error_message_messages() {
        let cases = [
            (
                RowErrorMessage::TooFewFields(2),
                "Expected 3 fields, found 2",
            ),
            (RowErrorMessage::EmptyKind, "Kind cannot be empty"),
            (
                RowErrorMessage::PriorityNotNumber("x".to_string()),
                "Priority 'x' is not a number",
            ),
            (
                RowErrorMessage::MaxAttemptsNotNumber("y".to_string()),
                "Max Attempts 'y' is not a number",
            ),
            (
                RowErrorMessage::Invalid(ValidationError::PriorityOutOfRange(42)),
                "priority 42 is out of range 0..=10",
            ),
        ];

        for (error, expected) in cases {
            assert_eq!(error.to_string(), expected);
        }
    }

    #[test]
    fn row_error_message_from_validation_error() {
        let message: RowErrorMessage = ValidationError::EmptyKind.into();

        assert_eq!(
            message,
            RowErrorMessage::Invalid(ValidationError::EmptyKind)
        );
    }

    #[test]
    fn row_error_display_and_source() {
        let error = RowError {
            row: 7,
            message: RowErrorMessage::TooFewFields(1),
        };

        assert_eq!(error.to_string(), "line 7: Expected 3 fields, found 1");
        assert_eq!(
            error.source().unwrap().to_string(),
            "Expected 3 fields, found 1"
        );
    }

    #[test]
    fn row_error_with_validation_error() {
        let error = RowError {
            row: 3,
            message: ValidationError::AttemptsOutOfRange(0).into(),
        };

        assert_eq!(
            error.to_string(),
            "line 3: max_attempts 0 is out of range 1..=255"
        );
        // transparent: the wrapped ValidationError has no source of its own
        assert!(error.source().unwrap().source().is_none());
    }

    #[test]
    fn transition_error_message() {
        let error = TransitionError {
            action: "start",
            from: "succeeded",
        };

        assert_eq!(error.to_string(), "cannot start from succeeded");
        assert!(error.source().is_none());
    }
}
