//! Job identities, validated requests, lifecycle transitions, and event history.

use std::fmt;

use uuid::Uuid;

/// A job's identity, distinct from the [`WorkerId`] that can start it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JobId(Uuid);

impl JobId {
    /// Generates a random version 4 UUID for a new job.
    pub fn generate() -> JobId {
        JobId(Uuid::new_v4())
    }
}

impl fmt::Display for JobId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Identifies the worker assigned to a running job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkerId(Uuid);

impl WorkerId {
    /// Generates a random version 4 UUID for a worker.
    pub fn generate() -> WorkerId {
        WorkerId(Uuid::new_v4())
    }
}

/// The rule that prevented a request from becoming a [`NewJob`].
#[derive(Debug, Clone, PartialEq)]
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

/// A validated priority from 0 through 10.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Priority(u8);

impl Priority {
    /// Wraps a priority in the inclusive range `0..=10`.
    ///
    /// # Errors
    ///
    /// Returns [`ValidationError::PriorityOutOfRange`] with the rejected value.
    pub fn new(value: u8) -> Result<Priority, ValidationError> {
        if value <= 10 {
            Ok(Priority(value))
        } else {
            Err(ValidationError::PriorityOutOfRange(value))
        }
    }

    /// Returns the numeric priority used for sorting and display.
    pub fn get(self) -> u8 {
        self.0
    }
}

/// A validated request that owns its kind and can be consumed by [`Job::new`].
#[derive(Debug, Clone, PartialEq)]
pub struct NewJob {
    kind: String,
    priority: Priority,
    max_attempts: u8,
}

impl NewJob {
    /// Validates the input before the job is assigned an ID.
    ///
    /// # Errors
    ///
    /// Returns [`ValidationError`] for an empty kind, a priority outside `0..=10`,
    /// or an attempt limit outside `1..=255`.
    pub fn new(kind: &str, priority: u8, max_attempts: u8) -> Result<NewJob, ValidationError> {
        if kind.is_empty() {
            return Err(ValidationError::EmptyKind);
        }
        let priority = Priority::new(priority)?;
        if max_attempts == 0 {
            return Err(ValidationError::AttemptsOutOfRange(max_attempts));
        }
        Ok(NewJob {
            kind: kind.to_string(),
            priority,
            max_attempts,
        })
    }

    /// Borrows the kind supplied in the request.
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// Returns the validated priority.
    pub fn priority(&self) -> Priority {
        self.priority
    }

    /// Returns the maximum number of times the job may start.
    pub fn max_attempts(&self) -> u8 {
        self.max_attempts
    }
}

/// The current status and its associated worker or failure reason.
#[derive(Debug, Clone, PartialEq)]
pub enum JobStatus {
    Pending,
    Running { worker: WorkerId },
    Succeeded,
    Failed { error: String },
    DeadLettered { error: String },
    Cancelled,
}

impl JobStatus {
    /// Returns the status name printed by the CLI and used in transition errors.
    pub fn name(&self) -> &'static str {
        match self {
            JobStatus::Pending => "pending",
            JobStatus::Running { .. } => "running",
            JobStatus::Succeeded => "succeeded",
            JobStatus::Failed { .. } => "failed",
            JobStatus::DeadLettered { .. } => "dead_lettered",
            JobStatus::Cancelled => "cancelled",
        }
    }

    /// Returns whether the queue should collect the job as a final result.
    pub fn is_finished(&self) -> bool {
        matches!(
            self,
            JobStatus::Succeeded | JobStatus::DeadLettered { .. } | JobStatus::Cancelled
        )
    }
}

/// A history entry for creation or an accepted transition.
#[derive(Debug, Clone, PartialEq)]
pub enum JobEvent {
    Created,
    Started { worker: WorkerId, attempt: u8 },
    Succeeded,
    Failed { attempt: u8, error: String },
    DeadLettered { error: String },
    Cancelled,
}

/// Describes an operation rejected in the current status.
#[derive(Debug, PartialEq)]
pub struct TransitionError {
    /// Name of the attempted operation.
    pub action: &'static str,
    /// Status in which the operation was attempted.
    pub from: &'static str,
}

/// A job with a generated ID, an attempt budget, and a chronological history.
#[derive(Debug)]
pub struct Job {
    id: JobId,
    kind: String,
    priority: Priority,
    max_attempts: u8,
    attempts: u8,
    status: JobStatus,
    history: Vec<JobEvent>,
}

impl Job {
    /// Creates a pending job and records [`JobEvent::Created`] as its first event.
    pub fn new(new: NewJob) -> Job {
        Job {
            id: JobId::generate(),
            kind: new.kind,
            priority: new.priority,
            max_attempts: new.max_attempts,
            attempts: 0,
            status: JobStatus::Pending,
            history: vec![JobEvent::Created],
        }
    }

    /// Returns the UUID-backed identity assigned at creation.
    pub fn id(&self) -> JobId {
        self.id
    }

    /// Borrows the kind used to select an executor.
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// Returns the priority supplied by the validated request.
    pub fn priority(&self) -> Priority {
        self.priority
    }

    /// Counts accepted starts, including retries.
    pub fn attempts(&self) -> u8 {
        self.attempts
    }

    /// Borrows the current status and any data it carries.
    pub fn status(&self) -> &JobStatus {
        &self.status
    }

    /// Borrows the events in the order they occurred.
    pub fn history(&self) -> &[JobEvent] {
        &self.history
    }

    /// Assigns the worker, increments the attempt count, and records the start.
    ///
    /// # Errors
    ///
    /// Only pending jobs and jobs with a retryable failure can start.
    pub fn start(&mut self, worker: WorkerId) -> Result<(), TransitionError> {
        match self.status {
            JobStatus::Pending | JobStatus::Failed { .. } => {
                self.attempts += 1;
                self.status = JobStatus::Running { worker };
                self.history.push(JobEvent::Started {
                    worker,
                    attempt: self.attempts,
                });
                Ok(())
            }
            _ => Err(self.cannot("start")),
        }
    }

    /// Records successful completion.
    ///
    /// # Errors
    ///
    /// Only a running job can succeed.
    pub fn succeed(&mut self) -> Result<(), TransitionError> {
        match self.status {
            JobStatus::Running { .. } => {
                self.status = JobStatus::Succeeded;
                self.history.push(JobEvent::Succeeded);
                Ok(())
            }
            _ => Err(self.cannot("succeed")),
        }
    }

    /// Records a failure and moves the job to the dead-letter state on its last attempt.
    ///
    /// # Errors
    ///
    /// Only a running job can fail.
    pub fn fail(&mut self, error: &str) -> Result<(), TransitionError> {
        let JobStatus::Running { .. } = self.status else {
            return Err(self.cannot("fail"));
        };
        let error = error.to_string();
        if self.attempts < self.max_attempts {
            self.history.push(JobEvent::Failed {
                attempt: self.attempts,
                error: error.clone(),
            });
            self.status = JobStatus::Failed { error };
        } else {
            self.history.push(JobEvent::DeadLettered {
                error: error.clone(),
            });
            self.status = JobStatus::DeadLettered { error };
        }
        Ok(())
    }

    /// Cancels a job waiting for its first or next attempt.
    ///
    /// # Errors
    ///
    /// Only pending jobs and jobs with a retryable failure can be cancelled.
    pub fn cancel(&mut self) -> Result<(), TransitionError> {
        match self.status {
            JobStatus::Pending | JobStatus::Failed { .. } => {
                self.status = JobStatus::Cancelled;
                self.history.push(JobEvent::Cancelled);
                Ok(())
            }
            _ => Err(self.cannot("cancel")),
        }
    }

    fn cannot(&self, action: &'static str) -> TransitionError {
        TransitionError {
            action,
            from: self.status.name(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATUSES: [&str; 6] = [
        "pending",
        "running",
        "succeeded",
        "failed",
        "dead_lettered",
        "cancelled",
    ];
    const ACTIONS: [&str; 4] = ["start", "succeed", "fail", "cancel"];
    const ALLOWED: [(&str, &str, &str); 6] = [
        ("pending", "start", "running"),
        ("pending", "cancel", "cancelled"),
        ("running", "succeed", "succeeded"),
        ("running", "fail", "failed"),
        ("failed", "start", "running"),
        ("failed", "cancel", "cancelled"),
    ];

    fn new_job(max_attempts: u8) -> Job {
        Job::new(NewJob::new("email_send", 3, max_attempts).unwrap())
    }

    fn apply(job: &mut Job, action: &str) -> Result<(), TransitionError> {
        match action {
            "start" => job.start(WorkerId::generate()),
            "succeed" => job.succeed(),
            "fail" => job.fail("boom"),
            "cancel" => job.cancel(),
            other => panic!("unknown action {other}"),
        }
    }

    /// Reaches the requested status using real transitions and a two-attempt budget.
    fn job_in(status: &str) -> Job {
        let mut job = new_job(2);
        let steps: &[&str] = match status {
            "pending" => &[],
            "running" => &["start"],
            "succeeded" => &["start", "succeed"],
            "failed" => &["start", "fail"],
            "dead_lettered" => &["start", "fail", "start", "fail"],
            "cancelled" => &["cancel"],
            other => panic!("unknown status {other}"),
        };
        for step in steps {
            apply(&mut job, step).unwrap();
        }
        assert_eq!(job.status().name(), status);
        job
    }

    #[test]
    fn new_job_validates_input() {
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

    #[test]
    fn allowed_transitions_change_status() {
        for (from, action, to) in ALLOWED {
            let mut job = job_in(from);
            assert_eq!(apply(&mut job, action), Ok(()), "{from} --{action}-->");
            assert_eq!(job.status().name(), to, "{from} --{action}-->");
        }
    }

    #[test]
    fn forbidden_transitions_keep_status() {
        for from in STATUSES {
            for action in ACTIONS {
                if ALLOWED.iter().any(|&(f, a, _)| f == from && a == action) {
                    continue;
                }
                let mut job = job_in(from);
                assert_eq!(
                    apply(&mut job, action),
                    Err(TransitionError { action, from }),
                    "{from} --{action}-->"
                );
                assert_eq!(job.status().name(), from);
            }
        }
    }

    #[test]
    fn last_failed_attempt_goes_to_dead_letter() {
        let mut job = job_in("failed");
        job.start(WorkerId::generate()).unwrap();
        job.fail("timeout").unwrap();
        assert_eq!(
            job.status(),
            &JobStatus::DeadLettered {
                error: "timeout".to_string()
            }
        );
        assert_eq!(job.attempts(), 2);
    }

    #[test]
    fn history_records_every_transition() {
        let mut job = new_job(3);
        let worker = WorkerId::generate();
        job.start(worker).unwrap();
        job.fail("timeout").unwrap();
        job.start(worker).unwrap();
        job.succeed().unwrap();
        let _ = job.cancel();
        assert_eq!(
            job.history(),
            &[
                JobEvent::Created,
                JobEvent::Started { worker, attempt: 1 },
                JobEvent::Failed {
                    attempt: 1,
                    error: "timeout".to_string()
                },
                JobEvent::Started { worker, attempt: 2 },
                JobEvent::Succeeded,
            ]
        );
    }
}
