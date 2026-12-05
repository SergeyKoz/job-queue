#![cfg_attr(any(doc, test), doc = include_str!("../README.md"))]

use std::collections::HashMap;

pub mod query;

use uuid::Uuid;

/// Job with a generated identity and an owned kind.
pub struct Job {
    /// Version 4 UUID assigned when the job is created.
    pub id: Uuid,
    /// Job kind supplied by the caller.
    pub kind: String,
}

/// Creates a [`Job`] with a random version 4 UUID and an owned copy of the kind.
///
/// # Panics
///
/// Panics if the system cannot supply randomness for the UUID.
pub fn new_job(kind: &str) -> Job {
    Job {
        id: Uuid::new_v4(),
        kind: kind.to_string(),
    }
}

/// Task parsed from one CSV data row.
#[derive(Debug)]
pub struct TaskRow {
    /// Job kind with surrounding whitespace removed by [`check_line`].
    pub kind: String,
    /// Priority from 0 through 10, supplied in the second CSV field.
    pub priority: u8,
    /// Maximum number of attempts supplied in the third CSV field.
    pub max_attempts: u8,
}

/// Outcome of a CSV preview, including accepted tasks and line-specific errors.
pub struct ImportReport {
    /// Number of nonblank data rows examined, including rejected rows.
    pub total: usize,
    /// All successfully parsed rows in file order, including repeated jobs.
    pub valid: Vec<TaskRow>,
    /// One-based physical line number and reason for each rejected row, in file order.
    pub errors: Vec<(usize, String)>,
}

/// Parses one comma-separated data row into an owned [`TaskRow`].
///
/// The fields are kind, priority, and maximum attempts, in that order.
/// Every comma separates fields. Each field is trimmed before validation.
///
/// # Errors
///
/// Returns a message for a field count other than three, an empty kind, a priority outside
/// the integer range `0..=10`, or a maximum attempt count that cannot be parsed as a [`u8`].
///
/// # Examples
///
/// ```rust
/// use job_queue::check_line;
///
/// let task = check_line(" email_send , 5, 3")?;
/// assert_eq!(task.kind, "email_send");
/// assert_eq!((task.priority, task.max_attempts), (5, 3));
/// assert!(check_line("email_send,high,3").is_err());
/// # Ok::<(), String>(())
/// ```
pub fn check_line(line: &str) -> Result<TaskRow, String> {
    let fields: Vec<&str> = line.split(',').map(str::trim).collect();
    let &[kind, priority, max_attempts] = fields.as_slice() else {
        return Err(format!("expected 3 fields, found {}", fields.len()));
    };
    if kind.is_empty() {
        return Err("kind is empty".to_string());
    }
    let Ok(priority @ 0..=10) = priority.parse::<u8>() else {
        return Err(format!(
            "priority \"{priority}\" must be an integer from 0 to 10"
        ));
    };
    let Ok(max_attempts) = max_attempts.parse::<u8>() else {
        return Err(format!(
            "max_attempts \"{max_attempts}\" must be an integer from 0 to 255"
        ));
    };
    Ok(TaskRow {
        kind: kind.to_string(),
        priority,
        max_attempts,
    })
}

/// Collects accepted tasks and row errors in an [`ImportReport`].
///
/// Each nonblank line is a job, starting with the first line. Repeated rows are kept.
/// Parsing continues after each error, preserving the original one-based line numbers.
///
/// # Examples
///
/// ```rust
/// use job_queue::preview;
///
/// let text = "email_send,5,3\n\nemail_send,5,3\nnotification_push,4";
/// let report = preview(text);
/// assert_eq!(report.total, 3);
/// assert_eq!(report.valid.len(), 2);
/// assert_eq!(report.errors, [(4, String::from("expected 3 fields, found 2"))]);
/// ```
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
            Err(reason) => report.errors.push((index + 1, reason)),
        }
    }
    report
}

/// Counts tasks by exact kind, borrowing each map key from the input rows.
///
/// # Panics
///
/// Panics with overflow checks enabled if more than [`u32::MAX`] tasks share one kind.
///
/// # Examples
///
/// ```rust
/// use job_queue::{check_line, count_by_kind};
///
/// let rows = [check_line("cleanup,4,1")?, check_line("cleanup,2,3")?];
/// let counts = count_by_kind(&rows);
/// assert_eq!(counts.get("cleanup"), Some(&2));
/// assert_eq!(rows[0].kind, "cleanup");
/// # Ok::<(), String>(())
/// ```
pub fn count_by_kind(tasks: &[TaskRow]) -> HashMap<&str, u32> {
    let mut counts = HashMap::new();
    for task in tasks {
        *counts.entry(task.kind.as_str()).or_insert(0) += 1;
    }
    counts
}

/// Returns the first row with the requested priority, or [`None`] if none matches.
pub fn find_by_priority(tasks: &[TaskRow], priority: u8) -> Option<&TaskRow> {
    tasks.iter().find(|task| task.priority == priority)
}

/// Returns rows whose kind matches exactly, preserving input order.
///
/// The references borrow from the task slice. The search string can be dropped as soon as
/// the call returns.
///
/// # Examples
///
/// ```rust
/// use job_queue::{by_kind, check_line};
///
/// let rows = [check_line("cleanup,4,1")?];
/// let found = {
///     let kind = String::from("cleanup");
///     by_kind(&rows, &kind)
/// };
/// assert!(std::ptr::eq(found[0], &rows[0]));
/// # Ok::<(), String>(())
/// ```
pub fn by_kind<'a>(tasks: &'a [TaskRow], kind: &str) -> Vec<&'a TaskRow> {
    tasks.iter().filter(|task| task.kind == kind).collect()
}

/// Returns the first row with the highest numeric priority, or [`None`] for an empty slice.
pub fn top_priority(tasks: &[TaskRow]) -> Option<&TaskRow> {
    let mut best = tasks.first()?;
    for task in tasks {
        if task.priority > best.priority {
            best = task;
        }
    }
    Some(best)
}

/// Selects rows within the inclusive priority bounds in input order.
///
/// Reversed bounds yield an empty result.
pub fn priority_between(tasks: &[TaskRow], min: u8, max: u8) -> Vec<&TaskRow> {
    tasks
        .iter()
        .filter(|task| (min..=max).contains(&task.priority))
        .collect()
}

#[cfg(test)]
/// Tests for job creation, CSV validation, and borrowing imported tasks.
mod tests {
    use super::*;

    /// Headerless CSV fixture with repeated jobs, a blank line, and two malformed rows.
    const SAMPLE: &str = "a,1,1\nb,1,1\na,1,1\n  \nbroken\nb,2,many\n";

    /// Checks that the job keeps the kind supplied at creation.
    #[test]
    fn new_job_keeps_kind() {
        assert_eq!(new_job("send_email").kind, "send_email");
    }

    /// Checks that two newly created jobs receive different IDs.
    #[test]
    fn ids_are_unique() {
        assert_ne!(new_job("a").id, new_job("a").id);
    }

    /// Checks field order, whitespace trimming, and the inclusive numeric limits.
    #[test]
    fn checks_valid_line() {
        let task = check_line(" email_send , 5 , 3 ").expect("line is valid");
        assert_eq!(task.kind, "email_send");
        assert_eq!(task.priority, 5);
        assert_eq!(task.max_attempts, 3);
        assert!(check_line("cleanup_expired,0,0").is_ok());
        assert!(check_line("webhook_delivery,10,255").is_ok());
    }

    /// Checks that malformed fields and rows produce a specific reason.
    #[test]
    fn explains_bad_lines() {
        assert_eq!(check_line(" ,5,3").unwrap_err(), "kind is empty");
        assert_eq!(
            check_line("email_send,5,256").unwrap_err(),
            "max_attempts \"256\" must be an integer from 0 to 255"
        );
        for priority in ["high", "", "-1", "11", "256"] {
            assert_eq!(
                check_line(&format!("email_send,{priority},3")).unwrap_err(),
                format!("priority \"{priority}\" must be an integer from 0 to 10")
            );
        }
        assert_eq!(
            check_line("notification_push,4").unwrap_err(),
            "expected 3 fields, found 2"
        );
        assert_eq!(
            check_line("cleanup_expired,3,2,unexpected").unwrap_err(),
            "expected 3 fields, found 4"
        );
    }

    /// Checks that repeated jobs are kept and rejected rows retain their physical line numbers.
    #[test]
    fn preview_keeps_repeated_jobs_and_reports_errors() {
        let report = preview(SAMPLE);
        assert_eq!(report.total, 5);
        assert_eq!(report.valid.len(), 3);
        assert_eq!(
            report.errors,
            vec![
                (5, "expected 3 fields, found 1".to_string()),
                (
                    6,
                    "max_attempts \"many\" must be an integer from 0 to 255".to_string()
                )
            ]
        );
    }

    /// Checks that the bundled practice CSV is read from its first job through its last.
    #[test]
    fn previews_practice_file() {
        let report = preview(include_str!("../jobs_import_practice.csv"));
        assert_eq!((report.total, report.valid.len()), (100, 90));
        assert_eq!(report.valid.first().unwrap().kind, "email_send");
        assert_eq!(report.valid.last().unwrap().kind, "video_transcode");
        let lines: Vec<_> = report.errors.iter().map(|(line, _)| *line).collect();
        assert_eq!(lines, [11, 23, 34, 45, 57, 68, 78, 91, 96, 101]);
    }

    /// Checks that repeated kinds contribute to the same count.
    #[test]
    fn counts_tasks_by_kind() {
        let report = preview(SAMPLE);
        let counts = count_by_kind(&report.valid);
        assert_eq!(counts["a"], 2);
        assert_eq!(counts["b"], 1);
        assert_eq!(report.valid.len(), 3);
    }

    /// Checks that the same tasks can be counted twice and read afterward.
    #[test]
    fn tasks_are_reusable_after_counting() {
        let report = preview(SAMPLE);
        let first = count_by_kind(&report.valid);
        let second = count_by_kind(&report.valid);
        assert_eq!(first, second);
        assert_eq!(report.valid[0].kind, "a");
    }

    /// CSV fixture with two email tasks at different priorities.
    const TASKS: &str = "email_send,5,3\nimage_resize,3,5\nemail_send,1,3\ncleanup_expired,4,1\n";

    /// Checks that a kind search returns references to the original rows.
    #[test]
    fn search_returns_references_into_tasks() {
        let report = preview(TASKS);
        let emails = by_kind(&report.valid, "email_send");
        assert_eq!(emails.len(), 2);
        assert!(std::ptr::eq(emails[0], &report.valid[0]));
        assert_eq!(report.valid.len(), 4);
    }

    /// Checks that matched rows remain usable after the search string goes out of scope.
    #[test]
    fn query_string_can_be_dropped_before_results() {
        let report = preview(TASKS);
        let found = {
            let kind = String::from("email_send");
            by_kind(&report.valid, &kind)
        };
        assert_eq!(found.len(), 2);
    }

    /// Checks exact priority lookup, the highest priority, and inclusive priority filtering.
    #[test]
    fn finds_by_priority() {
        let report = preview(TASKS);
        let kind = find_by_priority(&report.valid, 3).map(|task| task.kind.as_str());
        assert_eq!(kind, Some("image_resize"));
        assert!(find_by_priority(&report.valid, 9).is_none());
        assert!(std::ptr::eq(
            top_priority(&report.valid).unwrap(),
            &report.valid[0]
        ));
        assert_eq!(priority_between(&report.valid, 3, 4).len(), 2);
    }
}
