use crate::application::errors::JobError;
use crate::domain::errors::TransitionError;
use crate::domain::jobs::{Job, JobRepository, JobStatus, WorkerId};
use std::cmp::Reverse;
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

    #[allow(dead_code)]
    pub fn run_all<'a>(
        &self,
        mut queue: VecDeque<Job<'a>>,
    ) -> Result<Vec<Job<'a>>, TransitionError> {
        let mut done = Vec::new();
        while let Some(mut job) = queue.pop_front() {
            self.run_once(&mut job)?;
            if job.status().is_finished() {
                done.push(job);
            } else {
                queue.push_back(job);
            }
        }
        Ok(done)
    }

    pub fn run_pending<'a, R: JobRepository<'a>>(
        &self,
        repo: &mut R,
    ) -> Result<Vec<Job<'a>>, JobError> {
        // cloned() відпускає позику repo, тож нижче можна викликати update
        let mut pending: Vec<Job<'a>> = repo
            .list()?
            .into_iter()
            .filter(|job| matches!(job.status(), JobStatus::Pending))
            // .cloned()
            .collect();
        pending.sort_by_key(|job| Reverse(job.priority().get()));

        let mut queue = VecDeque::from(pending);
        let mut done = Vec::with_capacity(queue.len());

        while let Some(mut job) = queue.pop_front() {
            self.run_once(&mut job)?; // TransitionError -> JobError
            repo.update(job.clone())?; // RepoError -> JobError

            if job.status().is_finished() {
                done.push(job);
            } else {
                queue.push_back(job); // Failed: повтор у кінці черги
            }
        }

        Ok(done)
    }

    pub fn process_next<'a, R: JobRepository<'a>>(
        &self,
        repo: &R,
    ) -> Result<Option<Job<'a>>, JobError> {
        let Some(mut job) = repo.claim_next(self.worker)? else {
            return Ok(None);
        };

        self.execute(&mut job)?; // без lock
        repo.update(job.clone())?;

        Ok(Some(job))
    }

    fn run_once(&self, job: &mut Job) -> Result<(), TransitionError> {
        job.start(self.worker)?;
        self.execute(job)
    }

    fn execute(&self, job: &mut Job) -> Result<(), TransitionError> {
        match self.handler.call(job.kind(), job.attempts()) {
            Ok(true) => job.succeed(),
            Ok(false) => job.cancel(),
            Err(error) => job.fail(&error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::import::NewJob;
    use crate::domain::jobs::{Job, JobEvent, JobStatus};
    use crate::infrastructure::jobs_repository::InMemoryJobRepository;

    fn create_job(kind: &str, max_attempts: u8) -> Job<'_> {
        Job::new(NewJob::new(kind, 1, max_attempts).unwrap())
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

        let done = processor.run_all(queue).unwrap();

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

        let done = processor.run_all(queue).unwrap();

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

        let done = processor.run_all(queue).unwrap();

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

        let done = processor.run_all(queue).unwrap();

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

    #[test]
    fn run_all_propagates_transition_error() {
        let (processor, worker, mut queue) = create_processor(
            "image_resize",
            2,
            Handler(|_: &str, _: u8| -> Result<bool, String> { Ok(true) }),
        );

        let mut finished = create_job("email_send", 1);
        finished.start(worker).unwrap();
        finished.succeed().unwrap();
        queue.push_back(finished);

        assert!(matches!(
            processor.run_all(queue),
            Err(TransitionError {
                action: "start",
                from: "succeeded"
            })
        ));
    }

    #[test]
    fn run_pending_processes_only_pending_jobs_by_priority() {
        let worker = WorkerId::generate();
        let processor = JobProcessor::new(
            Handler(|kind: &str, attempt: u8| -> Result<bool, String> {
                match (kind, attempt) {
                    ("high", 1) => Err("timeout".to_string()),
                    ("medium", _) => Ok(false),
                    _ => Ok(true),
                }
            }),
            worker,
        );

        let mut repo = InMemoryJobRepository::default();
        for (kind, priority) in [("low", 1), ("high", 9), ("medium", 5)] {
            repo.insert(Job::new(NewJob::new(kind, priority, 2).unwrap()))
                .unwrap();
        }

        let mut running = create_job("running", 2);
        running.start(worker).unwrap();
        let running_id = *running.id();
        repo.insert(running).unwrap();

        let done = processor.run_pending(&mut repo).unwrap();

        // "high" падає на першій спробі, тому завершується останньою
        let results: Vec<_> = done
            .iter()
            .map(|job| (job.kind(), job.status().clone(), job.attempts()))
            .collect();
        assert_eq!(
            results,
            [
                ("medium", JobStatus::Canceled, 1),
                ("low", JobStatus::Succeeded, 1),
                ("high", JobStatus::Succeeded, 2),
            ]
        );

        // результати збережено в репозиторії
        for job in &done {
            let saved = repo.get(*job.id()).unwrap();
            assert_eq!(saved.status(), job.status());
            assert_eq!(saved.history(), job.history());
        }

        // job не в статусі Pending лишилась без змін
        let running = repo.get(running_id).unwrap();
        assert_eq!(running.status(), &JobStatus::Running { worker });
        assert_eq!(running.attempts(), 1);
    }
}
