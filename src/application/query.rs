use crate::domain::import::TaskRow;
use crate::domain::query::TaskQuery;

pub fn run<'a>(query: &TaskQuery, tasks: &'a [TaskRow]) -> Vec<&'a TaskRow<'a>> {
    tasks
        .iter()
        .filter(|TaskRow { job }| {
            let is_kind = query.kind.is_none_or(|expected| job.kind() == expected);

            let is_priority = query
                .priority
                .as_ref()
                .is_none_or(|range| range.contains(&job.priority().get()));

            let is_max_attempts = query
                .max_attempts
                .as_ref()
                .is_none_or(|range| range.contains(&job.max_attempts()));

            is_kind && is_priority && is_max_attempts
        })
        .collect()
}

pub fn top_priority<'a>(tasks: &[&'a TaskRow]) -> Option<&'a TaskRow<'a>> {
    let mut best = tasks.first()?;

    for task in tasks {
        if task.job.priority().get() > best.job.priority().get() {
            best = task;
        }
    }

    Some(best)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::import::NewJob;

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

    fn task(kind: &str, priority: u8, max_attempts: u8) -> TaskRow<'_> {
        TaskRow {
            job: NewJob::new(kind, priority, max_attempts).unwrap(),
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
                Some(task("report", 10, 2)),
            ),
            (
                "лише за kind (чутливий до регістру: 'email', але не 'Email')",
                TaskQuery {
                    kind: Some("email"),
                    priority: None,
                    max_attempts: None,
                },
                2,
                Some(task("email", 5, 1)),
            ),
            (
                "діапазон пріоритету включно з межами (1..=5)",
                TaskQuery {
                    kind: None,
                    priority: Some(1..=5),
                    max_attempts: None,
                },
                4, // priority: 1, 5, 3, 4
                Some(task("email", 5, 1)),
            ),
            (
                "комбінований фільтр по всіх трьох полях",
                TaskQuery {
                    kind: Some("email"),
                    priority: Some(1..=5),
                    max_attempts: Some(2..=5),
                },
                1, // лише email з priority: 1, max_attempts: 3
                Some(task("email", 1, 3)),
            ),
            (
                "нижні межі (priority 0, max_attempts 1)",
                TaskQuery {
                    kind: Some("webhook"),
                    priority: Some(0..=0),
                    max_attempts: Some(1..=1),
                },
                1,
                Some(task("webhook", 0, 1)),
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
            task("email", 1, 3),
            task("email", 5, 1),
            task("sms", 9, 5),
            task("push", 3, 10),
            task("webhook", 0, 1),
            task("report", 10, 2),
            task("Email", 4, 3), // для перевірки чутливості до регістру
        ]
    }
}
