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

    pub fn get(&mut self, job_id: JobId) -> Result<&Job<'a>, JobError> {
        Ok(self.repo.get(job_id)?)
    }

    pub fn cancel(&mut self, job_id: JobId) -> Result<&Job<'a>, JobError> {
        let mut job = self.get(job_id)?.clone();
        job.cancel()?;
        self.repo.update(job)?;

        Ok(self.get(job_id)?)
    }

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
