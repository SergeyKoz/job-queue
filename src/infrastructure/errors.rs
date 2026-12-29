use crate::application::errors::JobError;
use crate::domain::errors::TransitionError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RunError {
    #[error(transparent)]
    Cli(#[from] CliError),
    #[error(transparent)]
    FileRead(#[from] FileReadError),
    #[error(transparent)]
    Transition(#[from] TransitionError),
    #[error(transparent)]
    JobProcessing(#[from] JobError),
    #[error(transparent)]
    Config(#[from] ConfigError),
}

#[derive(Debug, Error)]
pub enum CliError {
    #[error("missing arg: {0}")]
    MissingArg(usize),
    #[error("unknown command: {0}")]
    UnknownCommand(String),
}

#[derive(Debug, Error)]
#[error("failed to read file `{path}`")]
pub struct FileReadError {
    pub path: String,
    #[source]
    pub source: std::io::Error,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid {var}: {reason}")]
    Invalid { var: &'static str, reason: String },
    #[error("{var}={value} is out of range {min}..={max}")]
    OutOfRange {
        var: &'static str,
        value: usize,
        min: usize,
        max: usize,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;
    use std::io;

    fn file_read_error() -> FileReadError {
        FileReadError {
            path: "missing.csv".to_string(),
            source: io::Error::new(io::ErrorKind::NotFound, "no such file"),
        }
    }

    #[test]
    fn cli_error_messages() {
        assert_eq!(CliError::MissingArg(2).to_string(), "missing arg: 2");
        assert_eq!(
            CliError::UnknownCommand("foo".to_string()).to_string(),
            "unknown command: foo"
        );
    }

    #[test]
    fn file_read_error_display_and_source() {
        let error = file_read_error();

        assert_eq!(error.to_string(), "failed to read file `missing.csv`");

        let source = error.source().unwrap();
        assert_eq!(source.to_string(), "no such file");
        assert_eq!(
            source.downcast_ref::<io::Error>().unwrap().kind(),
            io::ErrorKind::NotFound
        );
    }

    #[test]
    fn run_error_from_cli_error() {
        let error: RunError = CliError::MissingArg(1).into();

        assert!(matches!(error, RunError::Cli(CliError::MissingArg(1))));
        assert_eq!(error.to_string(), "missing arg: 1");
    }

    #[test]
    fn run_error_from_file_read_error_keeps_source() {
        let error: RunError = file_read_error().into();

        assert!(matches!(error, RunError::FileRead(ref e) if e.path == "missing.csv"));
        assert_eq!(error.to_string(), "failed to read file `missing.csv`");
        // transparent forwards source() to the inner error, so the io::Error is visible
        assert_eq!(error.source().unwrap().to_string(), "no such file");
    }

    #[test]
    fn run_error_from_transition_error() {
        let error: RunError = TransitionError {
            action: "cancel",
            from: "pending",
        }
        .into();

        assert!(matches!(
            error,
            RunError::Transition(TransitionError {
                action: "cancel",
                from: "pending"
            })
        ));
        assert_eq!(error.to_string(), "cannot cancel from pending");
    }

    // #[test]
    // fn run_error_no_jobs() {
    //     assert_eq!(RunError::NoJobs.to_string(), "No jobs");
    //     assert!(RunError::NoJobs.source().is_none());
    // }
}
