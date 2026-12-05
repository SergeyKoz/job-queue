#![cfg_attr(any(doc, test), doc = include_str!("../README.md"))]

use std::collections::HashMap;

use job_queue::{ImportReport, by_kind, count_by_kind, new_job, preview, top_priority};

/// Creates a job, previews a CSV file, or finds accepted tasks by kind.
///
/// The `find` command also prints the highest priority across all accepted rows.
///
/// # Panics
///
/// Panics if the file requested by `preview` or `find` cannot be read as UTF-8 text.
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
                task.kind, task.priority, task.max_attempts
            );
        }
        if let Some(task) = top_priority(&report.valid) {
            println!("top priority: {} ({})", task.priority, task.kind);
        }
        return;
    }
    let kind = args.get(1).map_or("noop", String::as_str);
    let job = new_job(kind);
    println!("created job {} ({})", job.id, job.kind);
}

/// Prints each rejected row's one-based line number and reason in report order.
fn print_errors(errors: &[(usize, String)]) {
    for (line, reason) in errors {
        println!("line {line}: {reason}");
    }
}

/// Prints import totals and accepted task counts sorted by kind.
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
