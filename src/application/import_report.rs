use crate::domain::errors::RowError;
use crate::domain::import::TaskRow;
use serde::Serialize;
use std::collections::BTreeMap;

pub struct ImportReport<'a> {
    pub tasks: Vec<TaskRow<'a>>,
    pub errors: Vec<RowError>,
}

#[derive(Debug, Serialize)]
pub struct ImportStats<'a> {
    pub by_kind: BTreeMap<&'a str, u32>,
    pub average_priority: f32,
    pub max_max_attempts: u8,
}

#[derive(Debug, Serialize)]
pub struct ErrorSummary {
    pub line: usize,
    pub error: String,
}

#[derive(Debug, Serialize)]
pub struct ImportSummary<'a> {
    pub total: usize,
    pub valid: usize,
    pub invalid: usize,
    pub stat: ImportStats<'a>,
    pub errors: Vec<ErrorSummary>,
}

impl<'a> ImportReport<'a> {
    pub fn count_tasks_stat(&self) -> ImportStats<'a> {
        let mut by_kind = BTreeMap::new();
        let mut max_max_attempts = 0;
        let mut priority_sum: u32 = 0;

        for TaskRow { job } in &self.tasks {
            *by_kind.entry(job.kind()).or_insert(0) += 1;

            if job.max_attempts() > max_max_attempts {
                max_max_attempts = job.max_attempts()
            }

            priority_sum += job.priority().get() as u32;
        }

        let average_priority: f32 = if !by_kind.is_empty() {
            priority_sum as f32 / self.tasks.len() as f32
        } else {
            0.0
        };

        ImportStats {
            by_kind,
            average_priority,
            max_max_attempts,
        }
    }

    pub fn summary(&self) -> ImportSummary<'_> {
        let invalid = self.errors.len();
        let valid = self.tasks.len();

        ImportSummary {
            total: valid + invalid,
            valid,
            invalid,
            stat: self.count_tasks_stat(),
            errors: self
                .errors
                .iter()
                .map(|e| ErrorSummary {
                    line: e.row,
                    error: e.message.to_string(),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::errors::{RowErrorMessage, ValidationError};
    use crate::domain::import::NewJob;

    fn task(kind: &str, priority: u8, max_attempts: u8) -> TaskRow<'_> {
        TaskRow {
            job: NewJob::new(kind, priority, max_attempts).unwrap(),
        }
    }

    #[test]
    fn count_tasks_stat_aggregates_tasks() {
        let report = ImportReport {
            tasks: vec![
                task("kind1", 1, 2),
                task("kind1", 2, 5),
                task("kind2", 3, 1),
                task("kind3", 4, 1),
            ],
            errors: vec![],
        };

        let stat = report.count_tasks_stat();

        assert_eq!(
            stat.by_kind,
            BTreeMap::from([("kind1", 2), ("kind2", 1), ("kind3", 1)])
        );
        assert_eq!(stat.average_priority, 2.5);
        assert_eq!(stat.max_max_attempts, 5);
    }

    #[test]
    fn count_tasks_stat_without_tasks() {
        let report = ImportReport {
            tasks: vec![],
            errors: vec![],
        };

        let stat = report.count_tasks_stat();

        assert!(stat.by_kind.is_empty());
        assert_eq!(stat.average_priority, 0.0);
        assert_eq!(stat.max_max_attempts, 0);
    }

    #[test]
    fn summary_counts_rows_and_maps_errors() {
        let report = ImportReport {
            tasks: vec![task("kind1", 2, 3)],
            errors: vec![
                RowError {
                    row: 2,
                    message: RowErrorMessage::EmptyKind,
                },
                RowError {
                    row: 4,
                    message: ValidationError::PriorityOutOfRange(11).into(),
                },
            ],
        };

        let summary = report.summary();

        assert_eq!(summary.total, 3);
        assert_eq!(summary.valid, 1);
        assert_eq!(summary.invalid, 2);
        assert_eq!(summary.stat.by_kind, BTreeMap::from([("kind1", 1)]));

        let errors: Vec<_> = summary
            .errors
            .iter()
            .map(|e| (e.line, e.error.clone()))
            .collect();
        assert_eq!(
            errors,
            [
                (2, "Kind cannot be empty".to_string()),
                (4, "priority 11 is out of range 0..=10".to_string()),
            ]
        );
    }
}
