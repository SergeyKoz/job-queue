//! Filters for selecting imported requests by kind, priority, and attempt limit.

use std::ops::RangeInclusive;

use crate::import::TaskRow;

/// Criteria for selecting [`TaskRow`] values. The default accepts every row.
#[derive(Default)]
pub struct TaskQuery<'q> {
    /// Exact, case-sensitive job kind to match.
    pub kind: Option<&'q str>,
    /// Inclusive range of accepted priorities.
    pub priority: Option<RangeInclusive<u8>>,
    /// Inclusive range of accepted attempt limits.
    pub max_attempts: Option<RangeInclusive<u8>>,
}

/// Checks whether a row satisfies every enabled condition.
pub fn matches(query: &TaskQuery, task: &TaskRow) -> bool {
    query.kind.is_none_or(|kind| task.job.kind() == kind)
        && query
            .priority
            .as_ref()
            .is_none_or(|range| range.contains(&task.job.priority().get()))
        && query
            .max_attempts
            .as_ref()
            .is_none_or(|range| range.contains(&task.job.max_attempts()))
}

/// Borrows matching rows in their original order. Results can outlive the query.
pub fn run<'a>(query: &TaskQuery, tasks: &'a [TaskRow]) -> Vec<&'a TaskRow> {
    tasks.iter().filter(|task| matches(query, task)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::preview;

    const TASKS: &str = "email_send,5,3\nimage_resize,4,3\nemail_send,1,3\ncleanup_expired,2,1\n";

    #[test]
    fn empty_query_returns_all() {
        let report = preview(TASKS);
        assert_eq!(run(&TaskQuery::default(), &report.valid).len(), 4);
    }

    #[test]
    fn filters_can_be_combined() {
        let report = preview(include_str!("../jobs_import_practice.csv"));
        let query = TaskQuery {
            kind: Some("email_send"),
            priority: Some(5..=10),
            max_attempts: Some(3..=3),
        };
        let found = run(&query, &report.valid);
        let priorities: Vec<_> = found.iter().map(|task| task.job.priority().get()).collect();
        assert_eq!(priorities, [5, 9, 6]);
        assert!(std::ptr::eq(found[0], &report.valid[0]));
    }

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
