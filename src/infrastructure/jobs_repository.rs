use crate::domain::errors::RepoError;
use crate::domain::jobs::{Job, JobEvent, JobId, JobRepository, JobStatus, WorkerId};
use crate::infrastructure::in_memory_db::{InMemoryDatabase, StoredEvent};
use std::sync::{Arc, RwLock};

#[derive(Default, Clone)]
pub struct InMemoryJobRepository<'a> {
    // jobs: HashMap<JobId, Job<'a>>,
    db: Arc<RwLock<InMemoryDatabase<'a>>>,
}

impl<'a> JobRepository<'a> for InMemoryJobRepository<'a> {
    fn insert(&self, job: Job<'a>) -> Result<(), RepoError> {
        let id = *job.id();
        let mut db = self.db.write()?;

        if db.jobs.contains_key(&id) {
            return Err(RepoError::AlreadyExists(id));
        }

        db.events.extend(
            job.history()
                .iter()
                .cloned()
                .map(|event| StoredEvent { job_id: id, event }),
        );

        db.jobs.insert(id, job);

        Ok(())
    }

    fn update(&self, job: Job<'a>) -> Result<(), RepoError> {
        let mut guard = self.db.write()?;
        let db = &mut *guard;
        let job_id = *job.id();

        let Some(item) = db.jobs.get_mut(&job_id) else {
            return Err(RepoError::NotFound(job_id));
        };

        if !job.history().starts_with(item.history()) {
            return Err(RepoError::Conflict(job_id));
        }

        let new_events = &job.history()[item.history().len()..];

        db.events.extend(
            new_events
                .iter()
                .cloned()
                .map(|event| StoredEvent { job_id, event }),
        );

        *item = job;

        Ok(())
    }

    fn get(&self, job_id: JobId) -> Result<Job<'a>, RepoError> {
        self.db
            .read()?
            .jobs
            .get(&job_id)
            .cloned()
            .ok_or(RepoError::NotFound(job_id))
    }

    fn list(&self) -> Result<Vec<Job<'a>>, RepoError> {
        Ok(self.db.read()?.jobs.values().cloned().collect())
    }

    fn claim_next(&self, worker: WorkerId) -> Result<Option<Job<'a>>, RepoError> {
        let mut guard = self.db.write()?;
        let db = &mut *guard;

        let Some(job) = db
            .jobs
            .values_mut()
            .filter(|job| matches!(job.status(), JobStatus::Pending | JobStatus::Failed { .. }))
            .max_by_key(|job| job.priority().get())
        else {
            return Ok(None);
        };

        let job_id = *job.id();
        job.start(worker).map_err(|_| RepoError::Conflict(job_id))?;

        Ok(Some(job.clone()))
    }

    fn events(&self, id: JobId) -> Result<Vec<JobEvent>, RepoError> {
        let db = self.db.read()?;

        if !db.jobs.contains_key(&id) {
            return Err(RepoError::NotFound(id));
        }

        Ok(db
            .events
            .iter()
            .filter(|event| event.job_id == id)
            .map(|event| event.event.clone())
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::import::NewJob;
    use crate::domain::jobs::{JobStatus, WorkerId};

    fn check_contract<'a>(repo: impl JobRepository<'a>) {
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
