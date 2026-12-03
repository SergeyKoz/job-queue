use super::TaskRow;
use std::collections::HashMap;

pub fn count_tasks_stat(tasks: &[TaskRow]) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for task in tasks {
        *counts.entry(task.kind.clone()).or_insert(0) += 1;
    }
    counts
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_tasks_stat_test() {
        let counts = count_tasks_stat(&[
            TaskRow {
                kind: String::from("kind1"),
                priority: 1,
                max_attempts: 2,
            },
            TaskRow {
                kind: String::from("kind1"),
                priority: 1,
                max_attempts: 1,
            },
            TaskRow {
                kind: String::from("kind2"),
                priority: 1,
                max_attempts: 1,
            },
            TaskRow {
                kind: String::from("kind3"),
                priority: 1,
                max_attempts: 1,
            },
        ]);

        assert_eq!(
            counts,
            HashMap::from([
                ("kind1".to_string(), 2),
                ("kind2".to_string(), 1),
                ("kind3".to_string(), 1)
            ])
        );
    }
}
