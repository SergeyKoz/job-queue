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

    fn list(&mut self) -> Result<Vec<&Job<'a>>, RepoError> {
        Ok(self.jobs.values().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::import::NewJob;
    use crate::domain::jobs::{JobStatus, WorkerId};

    fn check_contract<'a>(mut repo: impl JobRepository<'a>) {
        let mut job = Job::new(NewJob::new("email_send", 1, 2).unwrap());
        let id = *job.id();

        assert_eq!(repo.get(id).err(), Some(RepoError::NotFound(id)));
        assert_eq!(repo.update(job.clone()), Err(RepoError::NotFound(id)));
        assert!(repo.list().unwrap().is_empty());

        assert_eq!(repo.insert(job.clone()), Ok(()));
        assert_eq!(repo.get(id).unwrap().status(), &JobStatus::Pending);

        let worker = WorkerId::generate();
        job.start(worker).unwrap();
        assert_eq!(repo.insert(job.clone()), Err(RepoError::AlreadyExists(id)));
        assert_eq!(repo.get(id).unwrap().status(), &JobStatus::Pending);

        assert_eq!(repo.update(job), Ok(()));
        assert_eq!(
            repo.get(id).unwrap().status(),
            &JobStatus::Running { worker }
        );
        assert_eq!(repo.list().unwrap().len(), 1);
    }

    #[test]
    fn in_memory_repository_contract() {
        check_contract(InMemoryJobRepository::default());
    }
}
