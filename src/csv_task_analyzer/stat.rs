use super::ImportStats;
use super::TaskRow;
use std::collections::HashMap;

pub fn count_tasks_stat(tasks: &[TaskRow]) -> ImportStats {
    let mut stat = HashMap::new();
    let mut max_max_attempts = 0;
    let mut priority_sum = 0;

    for task in tasks {
        *stat.entry(task.kind.clone()).or_insert(0) += 1;

        if task.max_attempts > max_max_attempts {
            max_max_attempts = task.max_attempts
        }

        priority_sum += task.priority;
    }

    let average_priority: f32 = if !stat.is_empty() {
        priority_sum as f32 / tasks.len() as f32
    } else {
        0.0
    };

    ImportStats {
        task_stat: stat,
        average_priority,
        max_max_attempts,
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_tasks_stat_test() {
        let tasks = [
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
        ];

        let stat = count_tasks_stat(&tasks);

        assert_eq!(
            stat.task_stat,
            HashMap::from([
                ("kind1".to_string(), 2),
                ("kind2".to_string(), 1),
                ("kind3".to_string(), 1)
            ])
        );
        assert_eq!(stat.average_priority, 1.0);
        assert_eq!(stat.max_max_attempts, 2);

        // calculate stat with same collection
        let stat = count_tasks_stat(&tasks);
        assert_eq!(stat.max_max_attempts, 2);
    }
}
