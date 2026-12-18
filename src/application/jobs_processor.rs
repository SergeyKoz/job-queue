use crate::domain::jobs::{Job, WorkerId};
use std::collections::VecDeque;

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
    use crate::domain::import::{NewJob, Priority};
    use crate::domain::jobs::{Job, JobEvent, JobStatus};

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
