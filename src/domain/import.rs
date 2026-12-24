use crate::domain::errors::ValidationError;
use std::collections::HashMap;

#[derive(PartialEq, Debug)]
pub struct TaskRow<'a> {
    pub job: NewJob<'a>,
}

#[derive(PartialEq, Debug, Copy, Clone)]
pub struct Priority(u8);

impl Priority {
    pub fn new(value: u8) -> Result<Priority, ValidationError> {
        if value <= 10 {
            Ok(Priority(value))
        } else {
            Err(ValidationError::PriorityOutOfRange(value))
        }
    }

    pub fn get(self) -> u8 {
        self.0
    }
}

#[derive(PartialEq, Debug, Clone)]
pub struct NewJob<'a> {
    kind: &'a str,
    priority: Priority,
    max_attempts: u8,
}

impl<'a> NewJob<'a> {
    pub fn kind(&self) -> &'a str {
        self.kind
    }

    pub fn max_attempts(&self) -> u8 {
        self.max_attempts
    }

    pub fn priority(&self) -> Priority {
        self.priority
    }

    pub fn new(
        kind: &'a str,
        priority: u8,
        max_attempts: u8,
    ) -> Result<NewJob<'a>, ValidationError> {
        if kind.is_empty() {
            return Err(ValidationError::EmptyKind);
        }

        if max_attempts == 0 {
            return Err(ValidationError::AttemptsOutOfRange(max_attempts));
        }

        Ok(NewJob {
            kind,
            priority: Priority::new(priority)?,
            max_attempts,
        })
    }
}

pub struct ImportStats<'a> {
    pub task_stat: HashMap<&'a str, u32>,
    pub average_priority: f32,
    pub max_max_attempts: u8,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::errors::ValidationError;

    #[test]
    fn new_job_validate() {
        assert!(NewJob::new("email_send", 0, 1).is_ok());
        assert!(NewJob::new("email_send", 10, 255).is_ok());
        assert_eq!(
            NewJob::new("", 3, 2).unwrap_err(),
            ValidationError::EmptyKind
        );
        assert_eq!(
            NewJob::new("email_send", 11, 2).unwrap_err(),
            ValidationError::PriorityOutOfRange(11)
        );
        assert_eq!(
            NewJob::new("email_send", 3, 0).unwrap_err(),
            ValidationError::AttemptsOutOfRange(0)
        );
    }
}
