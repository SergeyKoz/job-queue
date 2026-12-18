use crate::domain::jobs::{Job, JobStatus};

pub fn calc_jobs_stat(jobs: &[Job]) -> (u32, u32, u32) {
    let dead_lettered = jobs
        .iter()
        .filter(|job| matches!(job.status(), JobStatus::DeadLettered { .. }))
        .count() as u32;

    let succeeded = jobs
        .iter()
        .filter(|job| matches!(job.status(), JobStatus::Succeeded))
        .count() as u32;

    let attempts: u32 = jobs.iter().map(|job| job.attempts() as u32).sum();

    (succeeded, dead_lettered, attempts)
}
