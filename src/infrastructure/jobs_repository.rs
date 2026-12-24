use crate::domain::errors::RepoError;
use crate::domain::jobs::{Job, JobId, JobRepository};
use std::collections::HashMap;

#[derive(Default)]
pub struct InMemoryJobRepository<'a> {
    jobs: HashMap<JobId, Job<'a>>,
}

impl<'a> JobRepository<'a> for InMemoryJobRepository<'a> {
    fn insert(&mut self, job: Job<'a>) -> Result<(), RepoError> {
        let id = *job.id();

        if self.jobs.contains_key(&id) {
            return Err(RepoError::AlreadyExists(id));
        }

        self.jobs.insert(id, job);

        Ok(())
    }

    fn update(&mut self, job: Job<'a>) -> Result<(), RepoError> {
        let Some(item) = self.jobs.get_mut(job.id()) else {
            return Err(RepoError::NotFound(*job.id()));
        };

        *item = job;

        Ok(())
    }

    fn get(&mut self, job_id: JobId) -> Result<&Job<'a>, RepoError> {
        self.jobs.get(&job_id).ok_or(RepoError::NotFound(job_id))
    }

    fn list(&mut self) -> Vec<&Job<'a>> {
        self.jobs.values().collect()
    }
}
