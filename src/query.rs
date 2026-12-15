use crate::csv_task_analyzer::models::TaskRow;
use std::ops::RangeInclusive;

pub struct TaskQuery<'a> {
    pub kind: Option<&'a str>,
    pub priority: Option<RangeInclusive<u8>>,
    pub max_attempts: Option<RangeInclusive<u8>>,
}

pub fn run<'a>(query: &TaskQuery, tasks: &'a [TaskRow]) -> Vec<&'a TaskRow<'a>> {
    tasks
        .iter()
        .filter(|TaskRow { job }| {
            let is_kind = query.kind.is_none_or(|expected| job.kind == expected);

            let is_priority = query
                .priority
                .as_ref()
                .is_none_or(|range| range.contains(&job.priority.get()));

            let is_max_attempts = query
                .max_attempts
                .as_ref()
                .is_none_or(|range| range.contains(&job.max_attempts));

            is_kind && is_priority && is_max_attempts
        })
        .collect()
}

pub fn top_priority<'a>(tasks: &[&'a TaskRow]) -> Option<&'a TaskRow<'a>> {
    let mut best = tasks.first()?;

    for task in tasks {
        if task.job.priority.get() > best.job.priority.get() {
            best = task;
        }
    }

    Some(best)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job::NewJob;
    use crate::job::Priority;

    #[test]
    fn filter_test() {
        let tasks = tasks();

        for (case_name, query, expected_count, expected_top_priority) in queries() {
            let filtered = run(&query, &tasks);
            let top_priority = top_priority(&filtered);

            assert_eq!(
                filtered.len(),
                expected_count,
                "Помилка у сценарії: {}",
                case_name
            );

            assert_eq!(
                top_priority,
                expected_top_priority.as_ref(),
                "Помилка у сценарії: {}",
                case_name
            );
        }
    }

    fn queries() -> Vec<(
        &'static str,
        TaskQuery<'static>,
        usize,
        Option<TaskRow<'static>>,
    )> {
        vec![
            (
                "порожній фільтр (повертає всі 7 завдань)",
                TaskQuery {
                    kind: None,
                    priority: None,
                    max_attempts: None,
                },
                7,
                Some(TaskRow {
                    job: NewJob {
                        kind: "report",
                        priority: Priority::new(100).expect("Test err"),
                        max_attempts: 2,
                    },
                }),
            ),
            (
                "лише за kind (чутливий до регістру: 'email', але не 'Email')",
                TaskQuery {
                    kind: Some("email"),
                    priority: None,
                    max_attempts: None,
                },
                2,
                Some(TaskRow {
                    job: NewJob {
                        kind: "email",
                        priority: Priority::new(5).expect("Test err"),
                        max_attempts: 1,
                    },
                }),
            ),
            (
                "діапазон пріоритету включно з межами (1..=5)",
                TaskQuery {
                    kind: None,
                    priority: Some(1..=5),
                    max_attempts: None,
                },
                4, // priority: 1, 5, 3, 4
                Some(TaskRow {
                    job: NewJob {
                        kind: "email",
                        priority: Priority::new(5).expect("Test err"),
                        max_attempts: 1,
                    },
                }),
            ),
            (
                "комбінований фільтр по всіх трьох полях",
                TaskQuery {
                    kind: Some("email"),
                    priority: Some(1..=5),
                    max_attempts: Some(2..=5),
                },
                1, // лише email з priority: 1, max_attempts: 3
                Some(TaskRow {
                    job: NewJob {
                        kind: "email",
                        priority: Priority::new(1).expect("Test err"),
                        max_attempts: 3,
                    },
                }),
            ),
            (
                "нижня межа u32 (нульові значення)",
                TaskQuery {
                    kind: Some("webhook"),
                    priority: Some(0..=0),
                    max_attempts: Some(0..=0),
                },
                1,
                Some(TaskRow {
                    job: NewJob {
                        kind: "webhook",
                        priority: Priority::new(0).expect("Test err"),
                        max_attempts: 0,
                    },
                }),
            ),
            (
                "відсутність збігів (неіснуючий kind)",
                TaskQuery {
                    kind: Some("billing"),
                    priority: None,
                    max_attempts: None,
                },
                0,
                None,
            ),
            (
                "відсутність збігів (діапазон поза межами даних)",
                TaskQuery {
                    kind: None,
                    priority: Some(101..=255),
                    max_attempts: None,
                },
                0,
                None,
            ),
        ]
    }

    fn tasks() -> Vec<TaskRow<'static>> {
        vec![
            TaskRow {
                job: NewJob {
                    kind: "email",
                    priority: Priority::new(1).expect("Test err"),
                    max_attempts: 3,
                },
            },
            TaskRow {
                job: NewJob {
                    kind: "email",
                    priority: Priority::new(5).expect("Test err"),
                    max_attempts: 1,
                },
            },
            TaskRow {
                job: NewJob {
                    kind: "sms",
                    priority: Priority::new(10).expect("Test err"),
                    max_attempts: 5,
                },
            },
            TaskRow {
                job: NewJob {
                    kind: "push",
                    priority: Priority::new(3).expect("Test err"),
                    max_attempts: 10,
                },
            },
            TaskRow {
                job: NewJob {
                    kind: "webhook",
                    priority: Priority::new(0).expect("Test err"), // нижня межа u32
                    max_attempts: 0,
                },
            },
            TaskRow {
                job: NewJob {
                    kind: "report",
                    priority: Priority::new(100).expect("Test err"),
                    max_attempts: 2,
                },
            },
            TaskRow {
                job: NewJob {
                    kind: "Email", // для перевірки чутливості до регістру
                    priority: Priority::new(4).expect("Test err"),
                    max_attempts: 3,
                },
            },
        ]
    }
}
