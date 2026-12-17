#![cfg_attr(any(doc, test), doc = include_str!("../README.md"))]

use std::collections::HashMap;

pub mod job;
pub mod query;

use job::NewJob;

/// A validated request from one CSV record.
#[derive(Debug)]
pub struct TaskRow {
    /// Validated values ready for [`job::Job::new`].
    pub job: NewJob,
}

/// A rejected record and its location in the original file.
#[derive(Debug, PartialEq)]
pub struct LineError {
    /// One-based physical line number, counting blank lines.
    pub line: usize,
    /// Reason shown by the CLI.
    pub reason: String,
}

/// Outcome of importing a CSV file, with records and errors in input order.
pub struct ImportReport {
    /// Number of nonblank data rows examined.
    pub total: usize,
    /// Accepted rows in file order, including repeated jobs.
    pub valid: Vec<TaskRow>,
    /// Problems found while importing the file.
    pub errors: Vec<LineError>,
}

/// Parses `kind,priority,max_attempts` and validates the request with [`NewJob::new`].
/// Surrounding whitespace is trimmed from each field.
///
/// # Errors
///
/// Returns a reason for an incorrect field count, an invalid number, an empty kind,
/// or a value outside the domain ranges.
///
/// # Examples
///
/// ```rust
/// use job_queue::check_line;
///
/// let row = check_line(" email_send , 5, 3")?;
/// assert_eq!(row.job.kind(), "email_send");
/// assert_eq!((row.job.priority().get(), row.job.max_attempts()), (5, 3));
/// assert!(check_line("email_send,11,3").is_err());
/// # Ok::<(), String>(())
/// ```
pub fn check_line(line: &str) -> Result<TaskRow, String> {
    let fields: Vec<&str> = line.split(',').map(str::trim).collect();
    let &[kind, priority, max_attempts] = fields.as_slice() else {
        return Err(format!("expected 3 fields, found {}", fields.len()));
    };
    let Ok(priority) = priority.parse::<u8>() else {
        return Err(format!(
            "priority \"{priority}\" must be an integer from 0 to 10"
        ));
    };
    let Ok(max_attempts) = max_attempts.parse::<u8>() else {
        return Err(format!(
            "max_attempts \"{max_attempts}\" must be an integer from 1 to 255"
        ));
    };
    match NewJob::new(kind, priority, max_attempts) {
        Ok(job) => Ok(TaskRow { job }),
        Err(err) => Err(err.to_string()),
    }
}

/// Reads a headerless CSV file and collects accepted rows and one-based line errors.
///
/// Every nonblank line is a separate request, including identical rows.
pub fn preview(text: &str) -> ImportReport {
    let mut report = ImportReport {
        total: 0,
        valid: Vec::new(),
        errors: Vec::new(),
    };
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        report.total += 1;
        match check_line(line) {
            Ok(task) => report.valid.push(task),
            Err(reason) => report.errors.push(LineError {
                line: index + 1,
                reason,
            }),
        }
    }
    report
}

/// Counts accepted rows by kind, borrowing the map keys from the requests.
pub fn count_by_kind(tasks: &[TaskRow]) -> HashMap<&str, u32> {
    let mut counts = HashMap::new();
    for task in tasks {
        *counts.entry(task.job.kind()).or_insert(0) += 1;
    }
    counts
}

/// Returns the first row with the requested priority, or [`None`] if none matches.
pub fn find_by_priority(tasks: &[TaskRow], priority: u8) -> Option<&TaskRow> {
    tasks
        .iter()
        .find(|task| task.job.priority().get() == priority)
}

/// Returns matching rows in file order. The result borrows from the rows alone.
pub fn by_kind<'a>(tasks: &'a [TaskRow], kind: &str) -> Vec<&'a TaskRow> {
    tasks
        .iter()
        .filter(|task| task.job.kind() == kind)
        .collect()
}

/// Returns the first row with the highest priority, or [`None`] for an empty slice.
pub fn top_priority(tasks: &[TaskRow]) -> Option<&TaskRow> {
    let mut best = tasks.first()?;
    for task in tasks {
        if task.job.priority() > best.job.priority() {
            best = task;
        }
    }
    Some(best)
}

/// Borrows rows whose priorities fall within the inclusive bounds.
pub fn priority_between(tasks: &[TaskRow], min: u8, max: u8) -> Vec<&TaskRow> {
    tasks
        .iter()
        .filter(|task| (min..=max).contains(&task.job.priority().get()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "a,1,1\n\nb,10,2\na,1,1\nbroken\n \t\nb,2\n";

    #[test]
    fn checks_valid_line() {
        let task = check_line(" email_send , 5 , 3 ").expect("line is valid");
        assert_eq!(task.job.kind(), "email_send");
        assert_eq!(task.job.priority().get(), 5);
        assert_eq!(task.job.max_attempts(), 3);
    }

    #[test]
    fn explains_bad_lines() {
        assert_eq!(
            check_line("email_send,high,3").unwrap_err(),
            "priority \"high\" must be an integer from 0 to 10"
        );
        assert_eq!(
            check_line("image_resize,2").unwrap_err(),
            "expected 3 fields, found 2"
        );
        assert_eq!(
            check_line("1,email_send,5,3").unwrap_err(),
            "expected 3 fields, found 4"
        );
        assert_eq!(
            check_line("email_send,5,256").unwrap_err(),
            "max_attempts \"256\" must be an integer from 1 to 255"
        );
    }

    #[test]
    fn applies_domain_rules() {
        assert_eq!(
            check_line("data_export,11,2").unwrap_err(),
            "priority 11 is out of range 0..=10"
        );
        assert_eq!(
            check_line("email_send,5,0").unwrap_err(),
            "max_attempts 0 is out of range 1..=255"
        );
        assert_eq!(check_line(" ,2,1").unwrap_err(), "kind must not be empty");
    }

    #[test]
    fn preview_keeps_repeated_rows_and_reports_physical_lines() {
        let report = preview(SAMPLE);
        assert_eq!(report.total, 5);
        assert_eq!(report.valid.len(), 3);
        assert_eq!(report.valid[0].job, report.valid[2].job);
        assert_eq!(
            report.errors,
            vec![
                LineError {
                    line: 5,
                    reason: "expected 3 fields, found 1".to_string()
                },
                LineError {
                    line: 7,
                    reason: "expected 3 fields, found 2".to_string()
                },
            ]
        );
    }

    #[test]
    fn previews_practice_file() {
        let report = preview(include_str!("../jobs_import_practice.csv"));
        assert_eq!((report.total, report.valid.len()), (100, 90));
        assert_eq!(report.valid[0].job.kind(), "email_send");
        let lines: Vec<_> = report.errors.iter().map(|error| error.line).collect();
        assert_eq!(lines, [11, 23, 34, 45, 57, 68, 78, 91, 96, 101]);
    }

    #[test]
    fn counts_tasks_by_kind() {
        let report = preview(SAMPLE);
        let counts = count_by_kind(&report.valid);
        assert_eq!(counts["a"], 2);
        assert_eq!(counts["b"], 1);
        assert_eq!(report.valid.len(), 3);
    }

    #[test]
    fn tasks_are_reusable_after_counting() {
        let report = preview(SAMPLE);
        let first = count_by_kind(&report.valid);
        let second = count_by_kind(&report.valid);
        assert_eq!(first, second);
        assert_eq!(report.valid[0].job.kind(), "a");
    }

    const TASKS: &str = "email_send,10,3\nimage_resize,3,5\nemail_send,1,3\ncleanup_expired,10,1\n";

    #[test]
    fn search_returns_references_into_tasks() {
        let report = preview(TASKS);
        let emails = by_kind(&report.valid, "email_send");
        assert_eq!(emails.len(), 2);
        assert!(std::ptr::eq(emails[0], &report.valid[0]));
        assert_eq!(report.valid.len(), 4);
    }

    #[test]
    fn query_string_can_be_dropped_before_results() {
        let report = preview(TASKS);
        let found = {
            let kind = String::from("email_send");
            by_kind(&report.valid, &kind)
        };
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn finds_by_priority_and_keeps_the_first_tie() {
        let report = preview(TASKS);
        let kind = find_by_priority(&report.valid, 10).map(|task| task.job.kind());
        assert_eq!(kind, Some("email_send"));
        assert!(find_by_priority(&report.valid, 7).is_none());
        assert!(std::ptr::eq(
            top_priority(&report.valid).unwrap(),
            &report.valid[0]
        ));
        assert!(top_priority(&[]).is_none());
        assert_eq!(priority_between(&report.valid, 3, 10).len(), 3);
    }
}
