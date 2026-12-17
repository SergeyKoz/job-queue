#![cfg_attr(any(doc, test), doc = include_str!("../README.md"))]

use std::collections::HashMap;
use std::error::Error;
use std::process::ExitCode;

use job_queue::error::AppError;
use job_queue::import::{ImportReport, LineError, count_by_kind, preview};
use job_queue::job::{Job, JobStatus, NewJob, WorkerId};
use job_queue::runner::run_all;
use job_queue::search::{by_kind, top_priority};

/// Prints command errors and their causes to stderr and sets the process exit code.
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            if let Some(source) = err.source() {
                eprintln!("  caused by: {source}");
            }
            ExitCode::FAILURE
        }
    }
}

/// Dispatches the four command forms from slide 28.
fn run(args: &[String]) -> Result<(), AppError> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["preview", path] => preview_file(path),
        ["find", path, kind] => find(path, kind),
        ["run", path] => run_file(path),
        ["create", kind] => create(kind),
        _ => Err(AppError::Usage),
    }
}

/// Retains the requested path and the underlying I/O error.
fn read(path: &str) -> Result<String, AppError> {
    std::fs::read_to_string(path).map_err(|source| AppError::Read {
        path: path.to_string(),
        source,
    })
}

fn preview_file(path: &str) -> Result<(), AppError> {
    let report = preview(&read(path)?);
    print_errors(&report.errors);
    print_summary(&report, &count_by_kind(&report.valid));
    Ok(())
}

fn find(path: &str, kind: &str) -> Result<(), AppError> {
    let report = preview(&read(path)?);
    for task in by_kind(&report.valid, kind) {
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
    Ok(())
}

fn run_file(path: &str) -> Result<(), AppError> {
    let report = preview(&read(path)?);
    let jobs = report
        .valid
        .into_iter()
        .map(|row| Job::new(row.job))
        .collect();
    for job in run_all(jobs, WorkerId::generate())? {
        print_job(&job);
    }
    Ok(())
}

fn create(kind: &str) -> Result<(), AppError> {
    let job = Job::new(NewJob::new(kind, 3, 3)?);
    println!("created job {} ({})", job.id(), job.kind());
    Ok(())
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
    use job_queue::job::{JobId, ValidationError};
    use std::io;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| arg.to_string()).collect()
    }

    #[test]
    fn unknown_command_is_usage_error() {
        assert!(matches!(run(&args(&["deploy"])), Err(AppError::Usage)));
        assert!(matches!(run(&args(&["preview"])), Err(AppError::Usage)));
        assert!(matches!(
            run(&args(&["create", "email_send", "extra"])),
            Err(AppError::Usage)
        ));
    }

    #[test]
    fn missing_file_keeps_io_error_as_source() {
        let path = format!("missing-{}.csv", JobId::generate());
        let err = run(&args(&["run", &path])).unwrap_err();
        assert!(matches!(&err, AppError::Read { path: requested, .. } if requested == &path));
        assert_eq!(err.to_string(), format!("cannot read {path}"));
        let source = err.source().unwrap().downcast_ref::<io::Error>().unwrap();
        assert_eq!(source.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn invalid_kind_is_reported() {
        let err = run(&args(&["create", ""])).unwrap_err();
        assert!(matches!(err, AppError::Invalid(ValidationError::EmptyKind)));
        assert_eq!(err.to_string(), "kind must not be empty");
    }
}
