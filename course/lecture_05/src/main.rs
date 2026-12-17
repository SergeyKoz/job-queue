#![cfg_attr(any(doc, test), doc = include_str!("../README.md"))]

use std::collections::{HashMap, VecDeque};

use job_queue::job::{Job, JobStatus, NewJob, WorkerId};
use job_queue::{ImportReport, LineError, by_kind, count_by_kind, preview, top_priority};

/// Creates a pending job, previews a CSV file, finds rows by kind, or runs the queue.
///
/// # Panics
///
/// Panics if a requested file cannot be read or a new job has an empty kind.
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 3 && args[1] == "preview" {
        let text = std::fs::read_to_string(&args[2]).expect("cannot read file");
        let report = preview(&text);
        print_errors(&report.errors);
        let counts = count_by_kind(&report.valid);
        print_summary(&report, &counts);
        return;
    }
    if args.len() >= 4 && args[1] == "find" {
        let text = std::fs::read_to_string(&args[2]).expect("cannot read file");
        let report = preview(&text);
        for task in by_kind(&report.valid, &args[3]) {
            println!(
                "{:<16} priority {}, max_attempts {}",
                task.job.kind(),
                task.job.priority().get(),
                task.job.max_attempts()
            );
        }
        if let Some(task) = top_priority(&report.valid) {
            println!(
                "top priority: {} ({})",
                task.job.priority().get(),
                task.job.kind()
            );
        }
        return;
    }
    if args.len() >= 3 && args[1] == "run" {
        let text = std::fs::read_to_string(&args[2]).expect("cannot read file");
        let report = preview(&text);
        let jobs = report
            .valid
            .into_iter()
            .map(|row| Job::new(row.job))
            .collect();
        for job in run_all(jobs) {
            print_job(&job);
        }
        return;
    }
    let kind = args.get(1).map_or("noop", String::as_str);
    let job = Job::new(NewJob::new(kind, 3, 3).unwrap());
    println!(
        "created job {} ({}, {})",
        job.id(),
        job.kind(),
        job.status().name()
    );
}

/// Runs ready jobs in queue order and appends retryable jobs to the back.
fn run_all(mut queue: VecDeque<Job>) -> Vec<Job> {
    let worker = WorkerId::generate();
    let mut done = Vec::new();
    while let Some(mut job) = queue.pop_front() {
        job.start(worker).expect("job from queue can start");
        match execute(job.kind(), job.attempts()) {
            Ok(()) => job.succeed().expect("running job can succeed"),
            Err(error) => job.fail(&error).expect("running job can fail"),
        }
        if job.status().is_finished() {
            done.push(job);
        } else {
            queue.push_back(job);
        }
    }
    done
}

/// Simulates one timeout for image resizing and a persistent error for report generation.
fn execute(kind: &str, attempt: u8) -> Result<(), String> {
    match (kind, attempt) {
        ("image_resize", 1) => Err("timeout".to_string()),
        ("report_generation", _) => Err("template not found".to_string()),
        _ => Ok(()),
    }
}

/// Prints the final status, attempt count, history length, and any dead-letter reason.
fn print_job(job: &Job) {
    print!(
        "{:<16} {:<14} attempts {}  events {}",
        job.kind(),
        job.status().name(),
        job.attempts(),
        job.history().len()
    );
    if let JobStatus::DeadLettered { error } = job.status() {
        print!("  ({error})");
    }
    println!();
}

/// Prints one-based CSV line numbers with the reason each row was rejected.
fn print_errors(errors: &[LineError]) {
    for error in errors {
        println!("line {}: {}", error.line, error.reason);
    }
}

/// Prints import totals and accepted row counts sorted by kind.
fn print_summary(report: &ImportReport, counts: &HashMap<&str, u32>) {
    println!(
        "\ntotal: {}, valid: {}, invalid: {}",
        report.total,
        report.valid.len(),
        report.errors.len()
    );
    println!("by kind:");
    let mut kinds: Vec<&str> = counts.keys().copied().collect();
    kinds.sort();
    for kind in kinds {
        println!("  {kind:<16} {}", counts[kind]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_practice_file_with_retries() {
        let report = preview(include_str!("../jobs_import_practice.csv"));
        let jobs = report
            .valid
            .into_iter()
            .map(|row| Job::new(row.job))
            .collect();
        let done = run_all(jobs);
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
