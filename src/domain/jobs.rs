use crate::domain::errors::{RepoError, TransitionError};
use crate::domain::import::{NewJob, Priority};
use std::fmt;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JobId(Uuid);

impl JobId {
    pub fn generate() -> JobId {
        JobId(Uuid::new_v4())
    }
}

impl fmt::Display for JobId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(PartialEq, Debug, Copy, Clone)]
pub struct WorkerId(Uuid);

impl WorkerId {
    pub fn generate() -> WorkerId {
        WorkerId(Uuid::new_v4())
    }
}

#[derive(PartialEq, Debug, Clone)]
pub enum JobStatus {
    Pending,
    Running { worker: WorkerId },
    Succeeded,
    Failed { error: String },
    DeadLettered { error: String },
    Canceled,
}

impl JobStatus {
    pub fn name(&self) -> &'static str {
        match self {
            JobStatus::Pending => "pending",
            JobStatus::Running { .. } => "running",
            JobStatus::Succeeded => "succeeded",
            JobStatus::Failed { .. } => "failed",
            JobStatus::DeadLettered { .. } => "dead_lettered",
            JobStatus::Canceled => "canceled",
        }
    }

    pub fn is_finished(&self) -> bool {
        matches!(
            self,
            JobStatus::Succeeded | JobStatus::DeadLettered { .. } | JobStatus::Canceled
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum JobEvent {
    Created,
    Started { worker: WorkerId, attempt: u8 },
    Succeeded,
    Failed { attempt: u8, error: String },
    DeadLettered { error: String },
    Cancelled,
}

pub struct StoredEvent {
    #[allow(dead_code)]
    pub job_id: JobId,
    #[allow(dead_code)]
    pub event: JobEvent,
}

#[derive(Clone)]
pub struct Job<'a> {
    id: JobId,
    task: NewJob<'a>,
    attempts: u8,
    status: JobStatus,
    history: Vec<JobEvent>,
}

impl Job<'_> {
    pub fn new(new_job: NewJob) -> Job {
        Job {
            id: JobId::generate(),
            task: new_job,
            attempts: 0,
            status: JobStatus::Pending,
            history: vec![JobEvent::Created],
        }
    }

    pub fn id(&self) -> &JobId {
        &self.id
    }

    pub fn kind(&self) -> &str {
        self.task.kind()
    }

    pub fn priority(&self) -> Priority {
        self.task.priority()
    }

    pub fn attempts(&self) -> u8 {
        self.attempts
    }

    pub fn status(&self) -> &JobStatus {
        &self.status
    }

    pub fn history(&self) -> &[JobEvent] {
        &self.history
    }

    pub fn start(&mut self, worker: WorkerId) -> Result<(), TransitionError> {
        match &self.status {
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

    pub fn fail(&mut self, error: &str) -> Result<(), TransitionError> {
        let JobStatus::Running { .. } = self.status else {
            return Err(self.cannot("fail"));
        };

        let error = error.to_string();

        if self.attempts < self.task.max_attempts() {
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

    pub fn cancel(&mut self) -> Result<(), TransitionError> {
        match &self.status {
            JobStatus::Running { .. } => {
                self.status = JobStatus::Canceled;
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

pub trait JobRepository<'a> {
    fn insert(&self, job: Job<'a>) -> Result<(), RepoError>;
    fn update(&self, job: Job<'a>) -> Result<(), RepoError>;
    fn get(&self, job_id: JobId) -> Result<Job<'a>, RepoError>;
    fn list(&self) -> Result<Vec<Job<'a>>, RepoError>;
    fn claim_next(&self, worker: WorkerId) -> Result<Option<Job<'a>>, RepoError>;

    #[allow(dead_code)]
    fn events(&self, id: JobId) -> Result<Vec<JobEvent>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_job(kind: &str, max_attempts: u8) -> Job<'_> {
        Job::new(NewJob::new(kind, 1, max_attempts).unwrap())
    }

    fn make_action(job: &mut Job, action: &str) -> Result<(), TransitionError> {
        match action {
            "start" => job.start(WorkerId::generate()),
            "succeed" => job.succeed(),
            "fail" => job.fail("err"),
            "cancel" => job.cancel(),
            other => panic!("unknown action {other}"),
        }
    }

    fn assert_transition_ok(job: &mut Job, action: &str) {
        assert!(make_action(job, action).is_ok());
    }

    fn assert_transition_err(job: &mut Job, action: &'static str, from: &'static str) {
        assert_eq!(
            make_action(job, action),
            Err(TransitionError { action, from }),
        );
    }

    #[test]
    fn test_status_transitions_from_pending() {
        let make = || {
            let job = create_job("test", 1);
            assert_eq!(job.status(), &JobStatus::Pending);

            job
        };

        assert_transition_ok(&mut make(), "start");
        assert_transition_err(&mut make(), "succeed", "pending");
        assert_transition_err(&mut make(), "fail", "pending");
        assert_transition_err(&mut make(), "cancel", "pending");
    }

    #[test]
    fn test_status_transitions_from_running() {
        let make = || {
            let mut job = create_job("test", 1);
            let worker = WorkerId::generate();
            job.start(worker).unwrap();
            assert_eq!(job.status(), &JobStatus::Running { worker });

            job
        };

        assert_transition_err(&mut make(), "start", "running");
        assert_transition_ok(&mut make(), "succeed");
        assert_transition_ok(&mut make(), "fail");
        assert_transition_ok(&mut make(), "cancel");
    }

    #[test]
    fn test_status_transitions_from_succeed() {
        let make = || {
            let mut job = create_job("test", 1);
            let worker = WorkerId::generate();
            job.start(worker).unwrap();
            job.succeed().unwrap();
            assert_eq!(job.status(), &JobStatus::Succeeded);

            job
        };

        assert_transition_err(&mut make(), "start", "succeeded");
        assert_transition_err(&mut make(), "succeed", "succeeded");
        assert_transition_err(&mut make(), "fail", "succeeded");
        assert_transition_err(&mut make(), "cancel", "succeeded");
    }

    #[test]
    fn test_status_transitions_from_failed() {
        let make = || {
            let mut job = create_job("test", 2);
            let worker = WorkerId::generate();
            job.start(worker).unwrap();
            job.fail("fail").unwrap();
            assert_eq!(
                job.status(),
                &JobStatus::Failed {
                    error: "fail".to_string()
                }
            );

            job
        };

        assert_transition_ok(&mut make(), "start");
        assert_transition_err(&mut make(), "succeed", "failed");
        assert_transition_err(&mut make(), "fail", "failed");
        assert_transition_err(&mut make(), "cancel", "failed");
    }

    #[test]
    fn test_status_transitions_from_dead_lettered() {
        let make = || {
            let mut job = create_job("test", 1);
            let worker = WorkerId::generate();
            job.start(worker).unwrap();
            job.fail("fail").unwrap();
            assert_eq!(
                job.status(),
                &JobStatus::DeadLettered {
                    error: "fail".to_string()
                }
            );

            job
        };

        assert_transition_err(&mut make(), "start", "dead_lettered");
        assert_transition_err(&mut make(), "succeed", "dead_lettered");
        assert_transition_err(&mut make(), "fail", "dead_lettered");
        assert_transition_err(&mut make(), "cancel", "dead_lettered");
    }

    #[test]
    fn test_status_transitions_from_dead_canceled() {
        let make = || {
            let mut job = create_job("test", 1);
            let worker = WorkerId::generate();
            job.start(worker).unwrap();
            job.cancel().unwrap();
            assert_eq!(job.status(), &JobStatus::Canceled);

            job
        };

        assert_transition_err(&mut make(), "start", "canceled");
        assert_transition_err(&mut make(), "succeed", "canceled");
        assert_transition_err(&mut make(), "fail", "canceled");
        assert_transition_err(&mut make(), "cancel", "canceled");
    }
}
