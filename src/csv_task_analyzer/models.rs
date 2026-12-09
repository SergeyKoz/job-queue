use std::collections::HashMap;

#[derive(PartialEq, Debug)]
pub struct RowError {
    pub row: usize,
    pub message: String,
}

#[derive(PartialEq, Debug)]
pub struct TaskRow {
    pub kind: String,
    pub priority: u32,
    pub max_attempts: u32,
}

pub struct ImportStats {
    pub task_stat: HashMap<String, u32>,
    pub average_priority: f32,
    pub max_max_attempts: u32,
}
