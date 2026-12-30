use crate::domain::jobs::{Job, JobStatus};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct JobsSummary {
    pub succeeded: u32,
    pub attempts: u32,
    pub dead_lettered: u32,
}

pub fn calc_jobs_stat(jobs: &[Job]) -> JobsSummary {
    let dead_lettered = jobs
        .iter()
        .filter(|job| matches!(job.status(), JobStatus::DeadLettered { .. }))
        .count() as u32;

    let succeeded = jobs
        .iter()
        .filter(|job| matches!(job.status(), JobStatus::Succeeded))
        .count() as u32;

    let attempts: u32 = jobs.iter().map(|job| job.attempts() as u32).sum();

    JobsSummary {
        succeeded,
        dead_lettered,
        attempts,
    }
}
