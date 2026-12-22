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
    #[error("Row is empty")]
    EmptyRow,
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
    #[error("Row already exists")]
    DuplicateRow,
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
