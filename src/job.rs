use std::fmt;
use uuid::Uuid;

pub struct JobId(Uuid);
pub struct WorkerId(Uuid);

impl WorkerId {
    pub fn new() -> WorkerId {
        WorkerId(Uuid::new_v4())
    }
}

#[derive(PartialEq, Debug)]
pub struct NewJob<'a> {
    pub kind: &'a str,
    pub priority: u8,
    pub max_attempts: u8,
}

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

impl<'a> NewJob<'a> {
    pub fn new(kind: &'a str, priority: u8, max_attempts: u8) -> Result<NewJob, ValidationError> {
        Ok(NewJob {
            kind,
            priority,
            max_attempts,
        })
    }
}

pub struct Job {}

// fn run_all(mut queue: VecDeque<Job>) -> Vec<Job> {
//     let worker = WorkerId::generate();
//     let mut done = Vec::new();
//     while let Some(mut job) = queue.pop_front() {
//         job.start(worker).expect("job from queue can start");
//         match execute(job.kind(), job.attempts()) {
//             Ok(()) => job.succeed().expect("running job can succeed"),
//             Err(error) => job.fail(&error).expect("running job can fail"),
//         }
//         if job.status().is_finished() {
//             done.push(job)
//         } else {
//             queue.push_back(job)
//         }
//     }
//     done
// }
