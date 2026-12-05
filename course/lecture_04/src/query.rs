//! Filters for selecting borrowed task rows by kind, priority, and maximum attempts.

use std::ops::RangeInclusive;

use crate::TaskRow;

/// Selection criteria for [`TaskRow`] values. The default matches every row.
#[derive(Default)]
pub struct TaskQuery<'q> {
    /// Exact, case-sensitive kind to match. An absent value accepts every kind.
    pub kind: Option<&'q str>,
    /// Inclusive range of accepted priorities, if specified.
    pub priority: Option<RangeInclusive<u8>>,
    /// Inclusive range of accepted maximum attempt counts, if specified.
    pub max_attempts: Option<RangeInclusive<u8>>,
}

/// Checks whether a [`TaskRow`] satisfies every enabled condition in a [`TaskQuery`].
pub fn matches(query: &TaskQuery, task: &TaskRow) -> bool {
    query.kind.is_none_or(|kind| task.kind == kind)
        && query
            .priority
            .as_ref()
            .is_none_or(|range| range.contains(&task.priority))
        && query
            .max_attempts
            .as_ref()
            .is_none_or(|range| range.contains(&task.max_attempts))
}

/// Returns references to matching tasks in input order.
///
/// The results borrow from the task slice and can outlive the [`TaskQuery`] and its kind string.
///
/// # Examples
///
/// ```rust
/// use job_queue::check_line;
/// use job_queue::query::{TaskQuery, run};
///
/// let rows = [check_line("cleanup,4,1")?, check_line("cleanup,2,3")?];
/// let found = {
///     let kind = String::from("cleanup");
///     let query = TaskQuery {
///         kind: Some(&kind),
///         priority: Some(3..=5),
///         max_attempts: Some(1..=2),
///     };
///     run(&query, &rows)
/// };
/// assert_eq!(found.len(), 1);
/// assert!(std::ptr::eq(found[0], &rows[0]));
/// # Ok::<(), String>(())
/// ```
pub fn run<'a>(query: &TaskQuery, tasks: &'a [TaskRow]) -> Vec<&'a TaskRow> {
    tasks.iter().filter(|task| matches(query, task)).collect()
}

#[cfg(test)]
/// Tests for combining filters and borrowing results independently of a query.
mod tests {
    use super::*;
    use crate::preview;

    /// CSV fixture with overlapping kinds and different priorities and attempt limits.
    const TASKS: &str = "email_send,5,3\nimage_resize,3,5\nemail_send,1,3\ncleanup_expired,4,1\n";

    /// Checks that a default query accepts every row.
    #[test]
    fn empty_query_returns_all() {
        let report = preview(TASKS);
        assert_eq!(run(&TaskQuery::default(), &report.valid).len(), 4);
    }

    /// Checks that a row must satisfy both kind and priority filters.
    #[test]
    fn filters_can_be_combined() {
        let report = preview(TASKS);
        let query = TaskQuery {
            kind: Some("email_send"),
            priority: Some(3..=5),
            max_attempts: None,
        };
        let found = run(&query, &report.valid);
        assert_eq!(found.len(), 1);
        assert!(std::ptr::eq(found[0], &report.valid[0]));
    }

    /// Checks that result references survive the query and its borrowed kind string.
    #[test]
    fn query_can_be_dropped_before_results() {
        let report = preview(TASKS);
        let found = {
            let kind = String::from("email_send");
            let query = TaskQuery {
                kind: Some(&kind),
                ..TaskQuery::default()
            };
            run(&query, &report.valid)
        };
        assert_eq!(found.len(), 2);
        assert!(std::ptr::eq(found[0], &report.valid[0]));
    }
}
