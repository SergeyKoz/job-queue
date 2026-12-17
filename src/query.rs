use crate::csv_task_analyzer::models::TaskRow;
use std::ops::RangeInclusive;

pub struct TaskQuery<'a> {
    pub kind: Option<&'a str>,
    pub priority: Option<RangeInclusive<u32>>,
    pub max_attempts: Option<RangeInclusive<u32>>,
}

pub fn run<'a>(query: &TaskQuery, tasks: &'a [TaskRow]) -> Vec<&'a TaskRow> {
    tasks
        .iter()
        .filter(|task| {
            let is_kind = query.kind.is_none_or(|expected| task.kind == expected);

            let is_priority = query
                .priority
                .as_ref()
                .is_none_or(|range| range.contains(&task.priority));

            let is_max_attempts = query
                .max_attempts
                .as_ref()
                .is_none_or(|range| range.contains(&task.max_attempts));

            is_kind && is_priority && is_max_attempts
        })
        .collect()
}

pub fn top_priority<'a>(tasks: &[&'a TaskRow]) -> Option<&'a TaskRow> {
    let mut best = tasks.first()?;

    for task in tasks {
        if task.priority > best.priority {
            best = task;
        }
    }

    Some(best)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn queries() -> Vec<(&'static str, TaskQuery<'static>, usize, Option<TaskRow>)> {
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
                    kind: "report".to_string(),
                    priority: 100,
                    max_attempts: 2,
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
                    kind: "email".to_string(),
                    priority: 5,
                    max_attempts: 1,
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
                    kind: "email".to_string(),
                    priority: 5,
                    max_attempts: 1,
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
                    kind: "email".to_string(),
                    priority: 1,
                    max_attempts: 3,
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
                    kind: "webhook".to_string(),
                    priority: 0,
                    max_attempts: 0,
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
                    priority: Some(101..=500),
                    max_attempts: None,
                },
                0,
                None,
            ),
        ]
    }

    fn tasks() -> Vec<TaskRow> {
        vec![
            TaskRow {
                kind: "email".to_string(),
                priority: 1,
                max_attempts: 3,
            },
            TaskRow {
                kind: "email".to_string(),
                priority: 5,
                max_attempts: 1,
            },
            TaskRow {
                kind: "sms".to_string(),
                priority: 10,
                max_attempts: 5,
            },
            TaskRow {
                kind: "push".to_string(),
                priority: 3,
                max_attempts: 10,
            },
            TaskRow {
                kind: "webhook".to_string(),
                priority: 0, // нижня межа u32
                max_attempts: 0,
            },
            TaskRow {
                kind: "report".to_string(),
                priority: 100,
                max_attempts: 2,
            },
            TaskRow {
                kind: "Email".to_string(), // для перевірки чутливості до регістру
                priority: 4,
                max_attempts: 3,
            },
        ]
    }
}
