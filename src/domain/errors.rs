use std::fmt;

#[derive(PartialEq, Debug)]
pub enum ValidationError {
    EmptyKind,
    PriorityOutOfRange(u8),
    AttemptsOutOfRange(u8),
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::EmptyKind => write!(f, "kind must not be empty"),
            ValidationError::PriorityOutOfRange(value) => {
                write!(f, "priority {value} is out of range 0..=10")
            }
            ValidationError::AttemptsOutOfRange(value) => {
                write!(f, "max_attempts {value} is out of range 1..=255")
            }
        }
    }
}

#[derive(PartialEq, Debug)]
pub struct TransitionError {
    pub action: &'static str,
    pub from: &'static str,
}
