#![cfg_attr(any(doc, test), doc = include_str!("../README.md"))]

use std::error::Error;

/// Slide 9. An explicit early return and the equivalent question-mark expression.
mod question_mark {
    use std::num::ParseIntError;

    #[allow(clippy::question_mark)]
    pub fn read_priority_match(text: &str) -> Result<u8, ParseIntError> {
        let value = match text.trim().parse::<u8>() {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        Ok(value)
    }

    pub fn read_priority(text: &str) -> Result<u8, ParseIntError> {
        let value = text.trim().parse::<u8>()?;
        Ok(value)
    }
}

/// Slide 10. The question mark converts a parse error through From.
mod with_from {
    use std::num::ParseIntError;

    #[derive(Debug)]
    pub enum ImportError {
        NotANumber(ParseIntError),
    }

    impl From<ParseIntError> for ImportError {
        fn from(err: ParseIntError) -> ImportError {
            ImportError::NotANumber(err)
        }
    }

    pub fn read_priority(text: &str) -> Result<u8, ImportError> {
        let value = text.trim().parse::<u8>()?; // ParseIntError -> ImportError
        Ok(value)
    }
}

/// Slide 12. Implement Display and Error by hand.
mod manual {
    use std::fmt;

    #[derive(Debug)]
    pub enum ValidationError {
        EmptyKind,
        PriorityOutOfRange(u8),
    }

    impl fmt::Display for ValidationError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::EmptyKind => write!(f, "kind must not be empty"),
                Self::PriorityOutOfRange(v) => {
                    write!(f, "priority {v} is out of range")
                }
            }
        }
    }

    impl std::error::Error for ValidationError {}
}

/// Slide 13. Derive the same traits and validate priorities from the course CSV.
mod derived {
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum ValidationError {
        #[error("kind must not be empty")]
        EmptyKind,
        #[error("priority {0} is out of range 0..=10")]
        PriorityOutOfRange(u8),
    }

    pub fn check_priority(value: u8) -> Result<u8, ValidationError> {
        if value <= 10 {
            Ok(value)
        } else {
            Err(ValidationError::PriorityOutOfRange(value))
        }
    }

    pub fn check_kind(kind: &str) -> Result<&str, ValidationError> {
        if kind.is_empty() {
            Err(ValidationError::EmptyKind)
        } else {
            Ok(kind)
        }
    }
}

/// Slide 14. Convert a domain error and keep the source of a file error.
mod wrapping {
    use std::io;

    use thiserror::Error;

    use crate::derived::{ValidationError, check_kind};

    #[derive(Debug, Error)]
    pub enum AppError {
        #[error("cannot read {path}")]
        Read {
            path: String,
            #[source]
            source: io::Error,
        },
        #[error(transparent)]
        Invalid(#[from] ValidationError),
    }

    pub fn read(path: &str) -> Result<String, AppError> {
        std::fs::read_to_string(path).map_err(|source| AppError::Read {
            path: path.to_string(),
            source,
        })
    }

    pub fn create(kind: &str) -> Result<String, AppError> {
        let kind = check_kind(kind)?; // ValidationError -> AppError
        Ok(kind.to_string())
    }
}

/// Slide 19. The caller can create a job and read its kind.
mod domain {
    use super::derived::ValidationError;

    pub struct Job {
        attempts: u8,
        pub kind: String,
    }

    pub fn create(kind: &str) -> Result<Job, ValidationError> {
        validate(kind)?;
        Ok(Job {
            attempts: job::initial_attempts(),
            kind: kind.to_string(),
        })
    }

    pub(crate) fn attempts(job: &Job) -> u8 {
        job.attempts
    }

    fn validate(kind: &str) -> Result<(), ValidationError> {
        super::derived::check_kind(kind).map(|_| ())
    }

    mod job {
        pub(super) fn initial_attempts() -> u8 {
            0
        }
    }
}

fn print_chain(err: &dyn Error) {
    println!("error: {err}");
    if let Some(source) = err.source() {
        println!("  caused by: {source}");
    }
}

fn main() -> Result<(), derived::ValidationError> {
    println!("{:?}", question_mark::read_priority_match(" 3 "));
    println!("{:?}", question_mark::read_priority("high"));
    match with_from::read_priority("high") {
        Ok(priority) => println!("priority {priority}"),
        Err(with_from::ImportError::NotANumber(err)) => println!("not a number: {err}"),
    }

    let manual = manual::ValidationError::PriorityOutOfRange(11);
    println!("{manual}");
    println!("{}", manual::ValidationError::EmptyKind);
    println!(
        "{:?}",
        derived::check_priority(11).map_err(|err| err.to_string())
    );
    println!("{:?}", derived::check_priority(3));

    if let Err(err) = wrapping::read("missing/jobs_import_practice.csv") {
        print_chain(&err);
    }
    if let Err(err) = wrapping::create("") {
        print_chain(&err);
    }
    println!("{:?}", wrapping::create("email_send"));

    let job = domain::create("email_send")?;
    println!("{} attempts={}", job.kind, domain::attempts(&job));
    Ok(())
}
