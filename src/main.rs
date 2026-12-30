mod application;
mod domain;
mod infrastructure;

use crate::application::import_report::ImportReport;
use crate::application::jobs_processor::{Handler, JobProcessor};
use crate::application::jobs_service::JobService;
use crate::application::jobs_stat::calc_jobs_stat;
use crate::application::query::{run, top_priority};
// use crate::application::tasks_stat::count_tasks_stat;
use crate::domain::jobs::WorkerId;
use crate::domain::query::TaskQuery;
use crate::infrastructure::app_config::AppConfig;
use crate::infrastructure::cli::{define_param, Command};
use crate::infrastructure::csv_parser::parse_tasks;
use crate::infrastructure::errors::RunError;
use crate::infrastructure::file_reader::load_content;
use crate::infrastructure::import_summary_renderer::render_import_summary;
use crate::infrastructure::jobs_repository::InMemoryJobRepository;
use crate::infrastructure::jobs_summary_renderer::render_jobs_summary;
use std::error::Error;
use std::process::ExitCode;

fn main() -> ExitCode {
    match run_command() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            if let Some(source) = error.source() {
                eprintln!("  caused by: {source}");
            }
            ExitCode::FAILURE
        }
    }
}

fn run_command() -> Result<(), RunError> {
    let command = define_param(1)?.parse::<Command>()?;

    let config = AppConfig::from_env()?;

    println!(
        "Config: workers: {}; max attempts: {}; output format: {}",
        config.workers, config.max_attempts, config.output_format,
    );

    if command == Command::Preview {
        let path = define_param(2)?;
        println!("Reading file: {}", path);
        println!();

        let content = load_content(&path)?;
        let import_report = parse_tasks(&content);

        println!(
            "{}",
            render_import_summary(&import_report.summary(), &config.output_format)?
        );
    }

    if command == Command::Find {
        let path = define_param(2)?;
        println!("Reading file: {}", path);

        let kind = define_param(3)?;
        println!("Find kind: {}", kind);

        let content = load_content(&path)?;
        let ImportReport { tasks, errors: _ } = parse_tasks(&content);

        let query = TaskQuery {
            kind: Some(&kind),
            priority: None, // Some(3..=5)
            max_attempts: None,
        };
        let found = run(&query, &tasks);
        let top_priority = top_priority(&found);

        println!("Found tasks: {}", found.len());
        println!("Top priority task: {:?}", top_priority);
    }

    if command == Command::Run {
        let path = define_param(2)?;
        println!("Reading file: {}", path);

        let content = load_content(&path)?;
        let ImportReport { tasks, errors: _ } = parse_tasks(&content);

        let handler = Handler(|kind: &str, attempt: u8| -> Result<bool, String> {
            match (kind, attempt) {
                ("image_resize", 1) => Err("timeout".to_string()),
                ("report_generation", _) => Err("template not found".to_string()),
                ("email_send", 5) => Ok(false),
                _ => Ok(true),
            }
        });

        // first iteration
        // let jobs = tasks.into_iter().map(|row| Job::new(row.job)).collect();
        // let done = processor.run_all(jobs)?;

        let repo = InMemoryJobRepository::default();
        let mut service = JobService::new(repo.clone());
        let processor = JobProcessor::new(handler, WorkerId::generate());
        let _ = service.import_jobs(&tasks);
        // let done = service.run_pending(&processor)?;

        let mut done = Vec::new();
        while let Some(job) = processor.process_next(&repo)? {
            if job.status().is_finished() {
                done.push(job); // Failed не додаємо: її ще візьмуть повторно
            }
        }

        if let Some(job) = done.first() {
            if let Err(error) = service.cancel(*job.id()) {
                println!("Cancel error: {}", error);
            }
        }

        let jobs_summary = calc_jobs_stat(&done);

        println!(
            "{}",
            render_jobs_summary(&jobs_summary, &config.output_format)?
        );
    }

    Ok(())
}
