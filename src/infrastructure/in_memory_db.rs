// use crate::domain::errors::RepoError;
use crate::domain::jobs::{Job, JobEvent, JobId};
use std::collections::HashMap;

// #[derive(Debug, PartialEq)]
pub struct StoredEvent {
    pub job_id: JobId,
    pub event: JobEvent,
}

#[derive(Default)]
pub struct InMemoryDatabase<'a> {
    pub jobs: HashMap<JobId, Job<'a>>,
    pub events: Vec<StoredEvent>, // таблиця job_events
}
