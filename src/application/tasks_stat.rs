use crate::domain::import::ImportStats;
use crate::domain::TaskRow;
use std::collections::HashMap;

pub fn count_tasks_stat<'a>(tasks: &[TaskRow<'a>]) -> ImportStats<'a> {
    let mut stat = HashMap::new();
    let mut max_max_attempts = 0;
    let mut priority_sum: u32 = 0;

    for TaskRow { job } in tasks {
        *stat.entry(job.kind()).or_insert(0) += 1;

        if job.max_attempts() > max_max_attempts {
            max_max_attempts = job.max_attempts()
        }

        priority_sum += job.priority().get() as u32;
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
    use crate::domain::import::NewJob;

    fn task(kind: &str, priority: u8, max_attempts: u8) -> TaskRow<'_> {
        TaskRow {
            job: NewJob::new(kind, priority, max_attempts).unwrap(),
        }
    }

    #[test]
    fn count_tasks_stat_test() {
        let tasks = [
            task("kind1", 1, 2),
            task("kind1", 1, 1),
            task("kind2", 1, 1),
            task("kind3", 1, 1),
        ];

        let stat = count_tasks_stat(&tasks);

        assert_eq!(
            stat.task_stat,
            HashMap::from([("kind1", 2), ("kind2", 1), ("kind3", 1)])
        );
        assert_eq!(stat.average_priority, 1.0);
        assert_eq!(stat.max_max_attempts, 2);

        // calculate stat with same collection
        let stat = count_tasks_stat(&tasks);
        assert_eq!(stat.max_max_attempts, 2);
    }
}
