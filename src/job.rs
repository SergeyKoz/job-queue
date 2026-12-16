use std::collections::VecDeque;
use std::fmt;
use std::fmt::Debug;
use uuid::Uuid;

#[derive(Debug)]
#[expect(dead_code)]
pub struct JobId(Uuid);

impl JobId {
    pub fn generate() -> JobId {
        JobId(Uuid::new_v4())
    }
}

#[derive(PartialEq, Debug, Copy, Clone)]
pub struct WorkerId(Uuid);

impl WorkerId {
    pub fn generate() -> WorkerId {
        WorkerId(Uuid::new_v4())
    }
}

// #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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

#[derive(PartialEq, Debug)]
pub struct NewJob<'a> {
    pub kind: &'a str,
    pub priority: Priority,
    pub max_attempts: u8,
}

#[derive(Debug)]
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

#[derive(Debug)]
pub struct TransitionError {
    #[expect(dead_code)]
    pub action: &'static str,
    #[expect(dead_code)]
    pub from: &'static str,
}

impl<'a> NewJob<'a> {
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

pub struct Job<'a> {
    id: JobId,
    task: NewJob<'a>,
    attempts: u8,
    status: JobStatus,
    history: Vec<JobEvent>,
}

#[derive(PartialEq, Debug)]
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
        self.task.kind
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

        if self.attempts < self.task.max_attempts {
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

pub struct Handler(pub fn(kind: &str, attempt: u8) -> Result<bool, String>);

impl Handler {
    pub fn call(&self, kind: &str, attempt: u8) -> Result<bool, String> {
        (self.0)(kind, attempt)
    }
}

pub struct JobProcessor {
    handler: Handler,
    worker: WorkerId,
}

impl JobProcessor {
    pub fn new(handler: Handler, worker: WorkerId) -> JobProcessor {
        JobProcessor { handler, worker }
    }

    pub fn run_all<'a>(&self, mut queue: VecDeque<Job<'a>>) -> Vec<Job<'a>> {
        let mut done = Vec::new();
        while let Some(mut job) = queue.pop_front() {
            job.start(self.worker).expect("job from queue can start");
            match self.handler.call(job.kind(), job.attempts()) {
                Ok(true) => job.succeed().expect("running job can succeed"),
                Ok(false) => job.cancel().expect("running job can canceled"),
                Err(error) => job.fail(&error).expect("running job can fail"),
            }
            if job.status().is_finished() {
                done.push(job)
            } else {
                queue.push_back(job)
            }
        }
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_job(kind: &str, max_attempts: u8) -> Job<'_> {
        Job::new(NewJob {
            kind,
            priority: Priority(1),
            max_attempts,
        })
    }

    fn create_processor<'a>(
        kind: &'a str,
        max_attempts: u8,
        handler: Handler,
    ) -> (JobProcessor, WorkerId, VecDeque<Job<'a>>) {
        let job = create_job(kind, max_attempts);
        let queue = VecDeque::from(vec![job]);
        let worker = WorkerId::generate();

        (JobProcessor::new(handler, worker), worker, queue)
    }

    #[test]
    fn run_job_succeeded() {
        let (processor, worker, queue) = create_processor(
            "image_resize",
            2,
            Handler(|_: &str, _: u8| -> Result<bool, String> { Ok(true) }),
        );

        let done = processor.run_all(queue);

        assert!(!done.is_empty());

        let job = done.first().unwrap();

        assert_eq!(job.status(), &JobStatus::Succeeded);
        assert_eq!(
            job.history(),
            [
                JobEvent::Created,
                JobEvent::Started { worker, attempt: 1 },
                JobEvent::Succeeded
            ]
        );
    }

    #[test]
    fn run_jobs_dead_lettered() {
        let (processor, worker, queue) = create_processor(
            "image_resize",
            2,
            Handler(|kind: &str, attempt: u8| -> Result<bool, String> {
                match (kind, attempt) {
                    ("image_resize", 1) => Err("timeout".to_string()),
                    ("image_resize", 2) => Err("timeout".to_string()),
                    _ => Ok(true),
                }
            }),
        );

        let done = processor.run_all(queue);

        assert!(!done.is_empty());

        let job = done.first().unwrap();

        assert_eq!(
            job.status(),
            &JobStatus::DeadLettered {
                error: "timeout".to_string()
            }
        );
        assert_eq!(
            job.history(),
            [
                JobEvent::Created,
                JobEvent::Started { worker, attempt: 1 },
                JobEvent::Failed {
                    attempt: 1,
                    error: "timeout".to_string()
                },
                JobEvent::Started { worker, attempt: 2 },
                JobEvent::DeadLettered {
                    error: "timeout".to_string()
                }
            ]
        );
    }

    #[test]
    fn run_jobs_succeeded_after_fail() {
        let (processor, worker, queue) = create_processor(
            "image_resize",
            2,
            Handler(|kind: &str, attempt: u8| -> Result<bool, String> {
                match (kind, attempt) {
                    ("image_resize", 1) => Err("timeout".to_string()),
                    _ => Ok(true),
                }
            }),
        );

        let done = processor.run_all(queue);

        assert!(!done.is_empty());

        let job = done.first().unwrap();

        assert_eq!(job.status(), &JobStatus::Succeeded);

        assert_eq!(
            job.history(),
            [
                JobEvent::Created,
                JobEvent::Started { worker, attempt: 1 },
                JobEvent::Failed {
                    attempt: 1,
                    error: "timeout".to_string()
                },
                JobEvent::Started { worker, attempt: 2 },
                JobEvent::Succeeded
            ]
        );
    }

    #[test]
    fn run_jobs_cancelled() {
        let (processor, worker, queue) = create_processor(
            "image_resize",
            2,
            Handler(|kind: &str, attempt: u8| -> Result<bool, String> {
                match (kind, attempt) {
                    ("image_resize", 1) => Err("timeout".to_string()),
                    ("image_resize", 2) => Ok(false),
                    _ => Ok(true),
                }
            }),
        );

        let done = processor.run_all(queue);

        assert!(!done.is_empty());

        let job = done.first().unwrap();

        assert_eq!(job.status(), &JobStatus::Canceled);

        assert_eq!(
            job.history(),
            [
                JobEvent::Created,
                JobEvent::Started { worker, attempt: 1 },
                JobEvent::Failed {
                    attempt: 1,
                    error: "timeout".to_string()
                },
                JobEvent::Started { worker, attempt: 2 },
                JobEvent::Cancelled
            ]
        );
    }
}
