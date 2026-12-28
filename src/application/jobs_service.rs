use crate::application::errors::JobError;
use crate::application::jobs_processor::JobProcessor;
use crate::domain::import::{NewJob, TaskRow};
use crate::domain::jobs::{Job, JobId, JobRepository};

pub struct JobService<R> {
    repo: R,
}

impl<'a, R: JobRepository<'a>> JobService<R> {
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    pub fn create(&mut self, new: NewJob<'a>) -> Result<JobId, JobError> {
        let job = Job::new(new);
        let id = *job.id();
        self.repo.insert(job)?;

        Ok(id)
    }

    pub fn get(&mut self, job_id: JobId) -> Result<Job<'a>, JobError> {
        Ok(self.repo.get(job_id)?)
    }

    pub fn cancel(&mut self, job_id: JobId) -> Result<Job<'a>, JobError> {
        let mut job = self.get(job_id)?.clone();
        job.cancel()?;
        self.repo.update(job)?;

        self.get(job_id)
    }

    #[allow(dead_code)]
    pub fn run_pending(&mut self, processor: &JobProcessor) -> Result<Vec<Job<'a>>, JobError> {
        processor.run_pending(&mut self.repo)
    }

    pub fn import_jobs(&mut self, rows: &'a [TaskRow]) -> Result<Vec<JobId>, JobError> {
        let mut ids = Vec::with_capacity(rows.len());

        for row in rows {
            ids.push(self.create(row.job.clone())?);
        }

        Ok(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::jobs_processor::Handler;
    use crate::domain::errors::{RepoError, TransitionError};
    use crate::domain::jobs::{JobEvent, JobStatus, WorkerId};
    use crate::infrastructure::jobs_repository::InMemoryJobRepository;

    struct BrokenRepository;

    fn unavailable() -> RepoError {
        RepoError::Unavailable("test".to_string())
    }

    impl<'a> JobRepository<'a> for BrokenRepository {
        fn insert(&self, _: Job<'a>) -> Result<(), RepoError> {
            Err(unavailable())
        }

        fn update(&self, _: Job<'a>) -> Result<(), RepoError> {
            Err(unavailable())
        }

        fn get(&self, _: JobId) -> Result<Job<'a>, RepoError> {
            Err(unavailable())
        }

        fn list(&self) -> Result<Vec<Job<'a>>, RepoError> {
            Err(unavailable())
        }

        fn claim_next(&self, _worker: WorkerId) -> Result<Option<Job<'a>>, RepoError> {
            Err(unavailable())
        }

        fn events(&self, _id: JobId) -> Result<Vec<JobEvent>, RepoError> {
            Err(unavailable())
        }
    }

    fn assert_unavailable<T>(result: Result<T, JobError>) {
        assert!(matches!(
            result,
            Err(JobError::Repo(RepoError::Unavailable(_)))
        ));
    }

    fn new_job(kind: &str) -> NewJob<'_> {
        NewJob::new(kind, 1, 2).unwrap()
    }

    #[test]
    fn create_and_get_job() {
        let mut service = JobService::new(InMemoryJobRepository::default());

        let id = service.create(new_job("email_send")).unwrap();

        let job = service.get(id).unwrap();
        assert_eq!(job.kind(), "email_send");
        assert_eq!(job.status(), &JobStatus::Pending);

        let unknown = JobId::generate();
        assert!(matches!(
            service.get(unknown),
            Err(JobError::Repo(RepoError::NotFound(id))) if id == unknown
        ));
    }

    #[test]
    fn cancel_only_running_job() {
        let mut service = JobService::new(InMemoryJobRepository::default());
        let id = service.create(new_job("email_send")).unwrap();

        assert!(matches!(
            service.cancel(id),
            Err(JobError::Transition(TransitionError {
                action: "cancel",
                from: "pending"
            }))
        ));
        assert_eq!(service.get(id).unwrap().status(), &JobStatus::Pending);

        let mut job = service.get(id).unwrap().clone();
        job.start(WorkerId::generate()).unwrap();
        service.repo.update(job).unwrap();

        assert_eq!(service.cancel(id).unwrap().status(), &JobStatus::Canceled);
        assert_eq!(service.get(id).unwrap().status(), &JobStatus::Canceled);
    }

    #[test]
    fn import_and_run_jobs() {
        let rows = ["email_send", "image_resize"].map(|kind| TaskRow { job: new_job(kind) });
        let mut service = JobService::new(InMemoryJobRepository::default());
        let processor = JobProcessor::new(Handler(|_, _| Ok(true)), WorkerId::generate());

        let ids = service.import_jobs(&rows).unwrap();
        assert_eq!(ids.len(), 2);
        assert_eq!(service.get(ids[1]).unwrap().kind(), "image_resize");

        assert_eq!(service.run_pending(&processor).unwrap().len(), 2);
        for id in ids {
            assert_eq!(service.get(id).unwrap().status(), &JobStatus::Succeeded);
        }
    }

    #[test]
    fn broken_repository_error_is_propagated() {
        let rows = [TaskRow {
            job: new_job("email_send"),
        }];
        let mut service = JobService::new(BrokenRepository);
        let processor = JobProcessor::new(Handler(|_, _| Ok(true)), WorkerId::generate());

        assert_unavailable(service.create(new_job("email_send")));
        assert_unavailable(service.get(JobId::generate()));
        assert_unavailable(service.cancel(JobId::generate()));
        assert_unavailable(service.import_jobs(&rows));
        assert_unavailable(service.run_pending(&processor));
    }
}
