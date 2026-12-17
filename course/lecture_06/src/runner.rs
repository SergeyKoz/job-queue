//! Execute jobs in queue order and retry failed attempts.

use std::collections::VecDeque;

use crate::job::{Job, TransitionError, WorkerId};

/// Runs each job until it reaches a terminal state, moving retries to the back.
///
/// # Errors
///
/// Returns the first [`TransitionError`] if a job rejects a queue operation.
pub fn run_all(mut queue: VecDeque<Job>, worker: WorkerId) -> Result<Vec<Job>, TransitionError> {
    let mut done = Vec::new();
    while let Some(mut job) = queue.pop_front() {
        job.start(worker)?;
        match execute(job.kind(), job.attempts()) {
            Ok(()) => job.succeed()?,
            Err(error) => job.fail(&error)?,
        }
        if job.status().is_finished() {
            done.push(job);
        } else {
            queue.push_back(job);
        }
    }
    Ok(done)
}

/// Simulates the worker for the job kinds in the practice CSV.
///
/// # Errors
///
/// An image resize times out once. Report generation fails on every attempt.
pub fn execute(kind: &str, attempt: u8) -> Result<(), String> {
    match (kind, attempt) {
        ("image_resize", 1) => Err("timeout".to_string()),
        ("report_generation", _) => Err("template not found".to_string()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::preview;
    use crate::job::{JobStatus, NewJob};

    fn job(kind: &str, max_attempts: u8) -> Job {
        Job::new(NewJob::new(kind, 3, max_attempts).unwrap())
    }

    #[test]
    fn retries_and_dead_letters() {
        let queue = VecDeque::from([job("image_resize", 3), job("report_generation", 2)]);
        let done = run_all(queue, WorkerId::generate()).unwrap();
        let summary: Vec<(&str, &str, u8)> = done
            .iter()
            .map(|job| (job.kind(), job.status().name(), job.attempts()))
            .collect();
        assert_eq!(
            summary,
            [
                ("image_resize", "succeeded", 2),
                ("report_generation", "dead_lettered", 2)
            ]
        );
    }

    #[test]
    fn finished_job_in_queue_is_an_error() {
        let mut finished = job("email_send", 1);
        finished.cancel().unwrap();
        let err = run_all(VecDeque::from([finished]), WorkerId::generate()).unwrap_err();
        assert_eq!(
            err,
            TransitionError {
                action: "start",
                from: "cancelled"
            }
        );
        assert_eq!(err.to_string(), "cannot start job in status cancelled");
    }

    #[test]
    fn runs_practice_file_with_retries() {
        let report = preview(include_str!("../jobs_import_practice.csv"));
        let jobs = report
            .valid
            .into_iter()
            .map(|row| Job::new(row.job))
            .collect();
        let done = run_all(jobs, WorkerId::generate()).unwrap();
        let succeeded = done
            .iter()
            .filter(|job| *job.status() == JobStatus::Succeeded)
            .count();
        let dead_lettered = done
            .iter()
            .filter(|job| matches!(job.status(), JobStatus::DeadLettered { .. }))
            .count();
        let attempts: usize = done.iter().map(|job| usize::from(job.attempts())).sum();
        assert_eq!((succeeded, dead_lettered, attempts), (81, 9, 109));
    }
}
