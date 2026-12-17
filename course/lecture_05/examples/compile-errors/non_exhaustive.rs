// rustc --edition 2024 non_exhaustive.rs
#[allow(dead_code)]
enum JobStatus {
    Pending,
    Running { worker: u32 },
    Succeeded,
    Failed { error: String },
    DeadLettered { error: String },
    Cancelled,
}

impl JobStatus {
    fn name(&self) -> &'static str {
        match self {
            JobStatus::Pending => "pending",
            JobStatus::Running { .. } => "running",
            JobStatus::Succeeded => "succeeded",
            JobStatus::Failed { .. } => "failed",
            JobStatus::DeadLettered { .. } => "dead_lettered",
            // E0004: the Cancelled variant is missing.
        }
    }
}

fn main() {
    println!("{}", JobStatus::Pending.name());
}
