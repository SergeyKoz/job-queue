//! Errors reported at the command-line boundary.

use std::io;

use thiserror::Error;

use crate::job::{TransitionError, ValidationError};

/// Describes an invalid command, an unreadable file, or a rejected job operation.
#[derive(Debug, Error)]
pub enum AppError {
    /// The command name or its arguments do not match a supported invocation.
    #[error("usage: job-queue <preview|find|run|create> ...")]
    Usage,
    /// Carries the requested path along with the original filesystem error.
    #[error("cannot read {path}")]
    Read {
        path: String,
        #[source]
        source: io::Error,
    },
    /// The request failed domain validation.
    #[error(transparent)]
    Invalid(#[from] ValidationError),
    /// A job rejected a lifecycle transition.
    #[error(transparent)]
    Transition(#[from] TransitionError),
}
