use std::collections::HashMap;

use crate::job::NewJob;

#[derive(PartialEq, Debug)]
pub struct RowError {
    pub row: usize,
    pub message: String,
}

#[derive(PartialEq, Debug)]
pub struct TaskRow<'a> {
    pub job: NewJob<'a>,
}

pub struct ImportStats<'a> {
    pub task_stat: HashMap<&'a str, u32>,
    pub average_priority: f32,
    pub max_max_attempts: u8,
}
