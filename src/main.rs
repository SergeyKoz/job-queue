mod common;
mod csv_task_analyzer;

use crate::common::Command;
use crate::csv_task_analyzer::parser::parse_tasks;
use crate::csv_task_analyzer::renderer::render_tasks_stat;
use crate::csv_task_analyzer::stat::count_tasks_stat;
use std::fs;

fn main() {
    let command = std::env::args().nth(1).expect("No command were provided");
    let command = command.parse::<Command>().unwrap();

    if command == Command::Preview {
        let path = std::env::args().nth(2).expect("No file were provided");
        println!("Reading file: {}", path);
        println!();

        let content = fs::read_to_string(&path).expect("Failed to read file");
        let (tasks, errors) = parse_tasks(&content);
        let stat = count_tasks_stat(&tasks);

        println!("{}", render_tasks_stat(&stat, &errors));
    }
}
