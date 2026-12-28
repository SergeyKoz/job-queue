use crate::domain::jobs::{Job, JobId, StoredEvent};
use std::collections::HashMap;

#[derive(Default)]
pub struct InMemoryDatabase<'a> {
    pub jobs: HashMap<JobId, Job<'a>>,
    pub events: Vec<StoredEvent>,
}
