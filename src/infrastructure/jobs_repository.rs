use crate::domain::errors::RepoError;
use crate::domain::jobs::{Job, JobEvent, JobId, JobRepository, JobStatus, StoredEvent, WorkerId};
use crate::infrastructure::in_memory_db::InMemoryDatabase;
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
    use std::collections::HashSet;
    use std::sync::Barrier;
    use std::thread;

    const THREADS: usize = 8;

    fn new_job(priority: u8) -> Job<'static> {
        Job::new(NewJob::new("email_send", priority, 2).unwrap())
    }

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

    #[test]
    fn concurrent_inserts_lose_no_jobs() {
        const JOBS_PER_THREAD: usize = 50;

        let repo = InMemoryJobRepository::default();
        let barrier = Barrier::new(THREADS);

        let inserted: HashSet<JobId> = thread::scope(|scope| {
            let handles: Vec<_> = (0..THREADS)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        (0..JOBS_PER_THREAD)
                            .map(|_| {
                                let job = new_job(1);
                                let id = *job.id();
                                repo.insert(job).unwrap();
                                id
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();

            handles
                .into_iter()
                .flat_map(|handle| handle.join().unwrap())
                .collect()
        });

        let stored: HashSet<JobId> = repo.list().unwrap().iter().map(|job| *job.id()).collect();

        assert_eq!(stored.len(), THREADS * JOBS_PER_THREAD);
        assert_eq!(stored, inserted);
        for id in stored {
            assert_eq!(repo.events(id).unwrap(), [JobEvent::Created]);
        }
    }

    #[test]
    fn concurrent_updates_of_same_version_conflict() {
        let repo = InMemoryJobRepository::default();
        let job = new_job(1);
        let id = *job.id();
        repo.insert(job).unwrap();

        let barrier = Barrier::new(2);

        // обидва потоки змінюють копію тієї самої версії задачі
        let results = thread::scope(|scope| {
            [WorkerId::generate(), WorkerId::generate()]
                .map(|worker| {
                    let mut copy = repo.get(id).unwrap();
                    let (repo, barrier) = (&repo, &barrier);
                    scope.spawn(move || {
                        copy.start(worker).unwrap();
                        barrier.wait();
                        (worker, repo.update(copy))
                    })
                })
                .map(|handle| handle.join().unwrap())
        });

        // порядок потоків невідомий, але переможець завжди один
        let (winner, loser) = match &results {
            [(worker, Ok(())), (_, error)] | [(_, error), (worker, Ok(()))] => (*worker, error),
            _ => panic!("both updates failed: {results:?}"),
        };
        assert_eq!(loser, &Err(RepoError::Conflict(id)));

        // у сховищі й журналі лише зміни переможця
        let expected = [
            JobEvent::Created,
            JobEvent::Started {
                worker: winner,
                attempt: 1,
            },
        ];
        let saved = repo.get(id).unwrap();
        assert_eq!(saved.status(), &JobStatus::Running { worker: winner });
        assert_eq!(saved.history(), expected);
        assert_eq!(repo.events(id).unwrap(), expected);
    }

    #[test]
    fn concurrent_claims_take_each_job_once() {
        const JOBS: usize = 100;

        let repo = InMemoryJobRepository::default();
        for i in 0..JOBS {
            repo.insert(new_job((i % 11) as u8)).unwrap();
        }

        let barrier = Barrier::new(THREADS);

        let claimed: Vec<JobId> = thread::scope(|scope| {
            let handles: Vec<_> = (0..THREADS)
                .map(|_| {
                    scope.spawn(|| {
                        let worker = WorkerId::generate();
                        let mut ids = Vec::new();

                        barrier.wait();
                        while let Some(job) = repo.claim_next(worker).unwrap() {
                            assert_eq!(job.status(), &JobStatus::Running { worker });
                            ids.push(*job.id());
                        }
                        ids
                    })
                })
                .collect();

            handles
                .into_iter()
                .flat_map(|handle| handle.join().unwrap())
                .collect()
        });

        // Vec рахує всі видачі, HashSet — унікальні задачі
        let unique: HashSet<JobId> = claimed.iter().copied().collect();
        assert_eq!(claimed.len(), JOBS);
        assert_eq!(unique.len(), JOBS);

        for job in repo.list().unwrap() {
            assert!(unique.contains(job.id()));
            assert_eq!(job.attempts(), 1);
        }
    }
}
