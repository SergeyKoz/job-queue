use thiserror::Error;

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
