#[derive(PartialEq, Debug)]
pub struct RowError {
    pub row: usize,
    pub message: String,
}

#[derive(PartialEq, Debug)]
pub struct TaskRow {
    pub kind: String,
    #[allow(dead_code)]
    pub priority: u32,
    #[allow(dead_code)]
    pub max_attempts: u32,
}
