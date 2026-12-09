mod common;
mod csv_task_analyzer;
mod query;

use crate::common::Command;

use crate::csv_task_analyzer::models::{RowError, TaskRow};
use crate::csv_task_analyzer::parser::parse_tasks;
use crate::csv_task_analyzer::renderer::render_tasks_stat;
use crate::csv_task_analyzer::stat::count_tasks_stat;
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

        let (tasks, errors) = load_tasks(&path);
        let stat = count_tasks_stat(&tasks);

        println!("{}", render_tasks_stat(&stat, &errors));
    }

    if command == Command::Find {
        let path = std::env::args().nth(2).expect("No file were provided");
        println!("Reading file: {}", path);

        let kind = std::env::args().nth(3).expect("No kind were provided");
        println!("Find kind: {}", kind);

        let (tasks, _) = load_tasks(&path);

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
}

fn load_tasks(path: &str) -> (Vec<TaskRow>, Vec<RowError>) {
    parse_tasks(&fs::read_to_string(path).expect("Failed to read file"))
}
