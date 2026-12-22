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
    #[error("No jobs")]
    NoJobs,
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
