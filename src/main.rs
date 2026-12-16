mod common;
mod csv_task_analyzer;
mod job;
mod query;

use crate::common::Command;
use crate::csv_task_analyzer::parser::parse_tasks;
use crate::csv_task_analyzer::renderer::render_tasks_stat;
use crate::csv_task_analyzer::stat::count_tasks_stat;
use crate::job::JobProcessor;
use crate::job::{Handler, Job, WorkerId};
use crate::query::run;
use crate::query::top_priority;
use crate::query::TaskQuery;
use std::fs;

fn main() {
    let command = std::env::args().nth(1).expect("No command were provided");
    let command = command.parse::<Command>().unwrap();

    if command == Command::Preview {
        let path = std::env::args().nth(2).expect("No file were provided");
        println!("Reading file: {}", path);
        println!();

        let content = fs::read_to_string(path).expect("Failed to read file");
        let (tasks, errors) = parse_tasks(&content);
        let stat = count_tasks_stat(&tasks);

        println!("{}", render_tasks_stat(&stat, &errors));
    }

    if command == Command::Find {
        let path = std::env::args().nth(2).expect("No file were provided");
        println!("Reading file: {}", path);

        let kind = std::env::args().nth(3).expect("No kind were provided");
        println!("Find kind: {}", kind);

        let content = fs::read_to_string(path).expect("Failed to read file");
        let (tasks, _) = parse_tasks(&content);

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
        let path = std::env::args().nth(2).expect("No file were provided");
        println!("Reading file: {}", path);

        let content = fs::read_to_string(path).expect("Failed to read file");
        let (tasks, _) = parse_tasks(&content);
        let jobs = tasks.into_iter().map(|row| Job::new(row.job)).collect();

        let handler = Handler(|kind: &str, attempt: u8| -> Result<bool, String> {
            match (kind, attempt) {
                ("image_resize", 1) => Err("timeout".to_string()),
                ("report_generation", _) => Err("template not found".to_string()),
                ("email_send", 5) => Ok(false),
                _ => Ok(true),
            }
        });

        let processor = JobProcessor::new(handler, WorkerId::generate());
        let done = processor.run_all(jobs);

        println!("Done jobs: {}", done.len());
        let job = done.first().expect("No task finished");

        println!("{:?}", job.id());
        println!("{:?}", job.history());
    }
}
