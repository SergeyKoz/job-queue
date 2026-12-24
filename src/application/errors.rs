use crate::domain::errors::{RepoError, TransitionError};
use thiserror::Error;

#[derive(Debug, Error)]
#[error("job processing error")]
pub enum JobError {
    #[error(transparent)]
    Repo(#[from] RepoError),
    #[error(transparent)]
    Transition(#[from] TransitionError),
}
