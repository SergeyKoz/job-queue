//! Borrow imported jobs by kind and priority, preserving file order.

use crate::import::TaskRow;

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
    use crate::import::preview;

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
