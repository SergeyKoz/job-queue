use std::collections::VecDeque;
use std::fmt;
use uuid::Uuid;
use uuid::Version::SortRand;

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
    pub action: &'static str,
    pub from: &'static str,
}

impl<'a> NewJob<'a> {
    pub fn new(
        kind: &'a str,
        priority: u8,
        max_attempts: u8,
    ) -> Result<NewJob<'a>, ValidationError> {
        // add validation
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
}

enum JobStatus {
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

impl Job<'_> {
    pub fn new(new_job: NewJob) -> Job {
        Job {
            id: JobId::generate(),
            task: new_job,
            attempts: 0,
            status: JobStatus::Pending,
        }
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

    pub fn start(&mut self, worker: WorkerId) -> Result<(), TransitionError> {
        match &self.status {
            JobStatus::Pending | JobStatus::Failed { .. } => {
                self.attempts += 1;
                self.status = JobStatus::Running { worker };
                Ok(())
            }
            _ => Err(self.cannot("start")),
        }
    }

    pub fn succeed(&mut self) -> Result<(), TransitionError> {
        match self.status {
            JobStatus::Running { .. } => {
                self.status = JobStatus::Succeeded;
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
            self.status = JobStatus::Failed { error };
        } else {
            self.status = JobStatus::DeadLettered { error };
        }

        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), TransitionError> {
        match &self.status {
            JobStatus::Pending | JobStatus::Failed { .. } => {
                self.status = JobStatus::Canceled;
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

pub fn run_all_jobs(mut queue: VecDeque<Job>) -> Vec<Job> {
    let worker = WorkerId::generate();
    let mut done = Vec::new();
    while let Some(mut job) = queue.pop_front() {
        job.start(worker).expect("job from queue can start");
        match execute(job.kind(), job.attempts()) {
            Ok(()) => job.succeed().expect("running job can succeed"),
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

fn execute(kind: &str, attempt: u8) -> Result<(), String> {
    match (kind, attempt) {
        ("image_resize", 1) => Err("timeout".to_string()),
        ("report_generation", _) => Err("template not found".to_string()),
        _ => Ok(()),
    }
}
