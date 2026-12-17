#![cfg_attr(any(doc, test), doc = include_str!("../README.md"))]

use std::collections::VecDeque;

use structs::TaskRow;
use uuid::Uuid;

/// Slide 5. Named fields, a tuple struct, and a unit struct.
mod structs {
    use uuid::Uuid;

    pub struct TaskRow {
        pub kind: String,
        pub priority: u8,
        pub max_attempts: u8,
    }

    pub struct JobId(Uuid);

    pub struct Shutdown;

    pub fn demo() {
        let row = TaskRow {
            kind: String::from("email_send"),
            priority: 5,
            max_attempts: 3,
        };
        let job_id = JobId(Uuid::new_v4());
        let _stop = Shutdown;
        println!("{},{},{}", row.kind, row.priority, row.max_attempts);
        println!("job {}", job_id.0);
    }
}

/// Slide 6. Methods that borrow, mutate, or consume a job.
mod methods {
    pub struct Job {
        kind: String,
        attempts: u8,
    }

    impl Job {
        pub fn new(kind: &str) -> Job {
            Job {
                kind: kind.to_string(),
                attempts: 0,
            }
        }

        pub fn kind(&self) -> &str {
            &self.kind
        }

        pub fn record_attempt(&mut self) {
            self.attempts += 1
        }

        pub fn into_kind(self) -> String {
            self.kind
        }
    }

    pub fn demo() {
        let mut job = Job::new("email_send");
        job.record_attempt(); // Job::record_attempt(&mut job)
        println!("{}", job.kind());
        let kind = job.into_kind(); // Moves the string out of the job.
        println!("{kind}");
    }
}

/// Slide 7. With two raw UUIDs, the compiler accepts swapped arguments.
fn assign(job: Uuid, worker: Uuid) -> String {
    format!("job {} -> worker {}", job.simple(), worker.simple())
}

/// Worker identity stored by the running status on slide 9.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkerId(Uuid);

/// The six statuses matched exhaustively on slide 12.
#[derive(Debug, Clone, PartialEq)]
pub enum JobStatus {
    Pending,
    Running { worker: WorkerId },
    Succeeded,
    Failed { error: String },
    DeadLettered { error: String },
    Cancelled,
}

impl JobStatus {
    /// Returns a printable name for every variant.
    pub fn name(&self) -> &'static str {
        match self {
            JobStatus::Pending => "pending",
            JobStatus::Running { .. } => "running",
            JobStatus::Succeeded => "succeeded",
            JobStatus::Failed { .. } => "failed",
            JobStatus::DeadLettered { .. } => "dead_lettered",
            JobStatus::Cancelled => "cancelled",
        }
    }
}

fn describe(status: &JobStatus) -> String {
    match status {
        JobStatus::Running { worker } => format!("runs on {}", worker.0),
        JobStatus::Failed { error } | JobStatus::DeadLettered { error } => {
            format!("last error: {error}")
        }
        other => other.name().to_string(),
    }
}

fn level(priority: u8) -> String {
    match priority {
        0..=2 => "low".to_string(),
        3 => "normal".to_string(),
        p @ 4..=10 => format!("high ({p})"),
        _ => "invalid".to_string(),
    }
}

fn execute(kind: &str, attempt: u8) -> Result<(), String> {
    match (kind, attempt) {
        ("image_resize", 1) => Err("timeout".to_string()),
        ("report_generation", _) => Err("template not found".to_string()),
        _ => Ok(()),
    }
}

/// Finds a row borrowed from the input slice for the `let else` example on slide 14.
fn find_by_priority(tasks: &[TaskRow], priority: u8) -> Option<&TaskRow> {
    tasks.iter().find(|task| task.priority == priority)
}

fn print_kind(tasks: &[TaskRow], priority: u8) {
    let Some(task) = find_by_priority(tasks, priority) else {
        println!("no task with priority {priority}");
        return;
    };
    println!("priority {priority}: {}", task.kind);
}

fn drain(mut queue: VecDeque<String>) -> u32 {
    let mut handled = 0;
    while let Some(kind) = queue.pop_front() {
        println!("handle {kind}");
        handled += 1;
    }
    handled
}

/// Slide 19. Independent flags can represent contradictory job states.
pub struct JobState {
    pub is_running: bool,
    pub is_done: bool,
    pub is_cancelled: bool,
    pub error: Option<String>,
}

/// Slide 20. A private tuple field routes construction through a range check.
mod domain {
    pub struct Priority(u8);

    impl Priority {
        pub fn new(value: u8) -> Result<Priority, String> {
            if value <= 10 {
                Ok(Priority(value))
            } else {
                Err(format!("priority {value} is out of range 0..=10"))
            }
        }

        pub fn get(&self) -> u8 {
            self.0
        }
    }
}

fn main() {
    structs::demo();
    methods::demo();

    // Swapping the raw UUIDs still compiles.
    let job_id = Uuid::new_v4();
    let worker_id = Uuid::new_v4();
    let wrong = assign(worker_id, job_id);
    println!("{wrong}");

    // Some variants carry a worker or a failure reason.
    let worker = WorkerId(Uuid::new_v4());
    let statuses = [
        JobStatus::Pending,
        JobStatus::Running { worker },
        JobStatus::Succeeded,
        JobStatus::Failed {
            error: String::from("timeout"),
        },
        JobStatus::DeadLettered {
            error: String::from("template not found"),
        },
        JobStatus::Cancelled,
    ];
    for status in &statuses {
        println!("{:<14} {}", status.name(), describe(status));
    }

    // Match on named fields, ranges, and tuples.
    let row = TaskRow {
        kind: String::from("report_generation"),
        priority: 8,
        max_attempts: 2,
    };
    let TaskRow { kind, priority, .. } = &row;
    println!("{kind} priority {priority}");
    for priority in [0, 3, 10, 11] {
        println!("priority {priority}: {}", level(priority));
    }
    println!("{:?}", execute("image_resize", 1));
    println!("{:?}", execute("report_generation", 2));
    println!("{:?}", execute("email_send", 1));

    // Destructure one variant, return on a missing row, and drain the queue.
    let failed = JobStatus::Failed {
        error: String::from("timeout"),
    };
    if let JobStatus::Failed { error } = &failed {
        println!("will retry after: {error}");
    }
    let tasks = vec![row];
    print_kind(&tasks, 8);
    print_kind(&tasks, 7);
    let queue = VecDeque::from([String::from("email_send"), String::from("cleanup_expired")]);
    println!("handled {}", drain(queue));

    // Handle an absent row or a rejected priority.
    let kind = find_by_priority(&tasks, 8)
        .map(|task| task.kind.as_str())
        .unwrap_or("unknown");
    println!("{kind}");
    match domain::Priority::new(11) {
        Ok(priority) => println!("ok: {}", priority.get()),
        Err(reason) => println!("rejected: {reason}"),
    }
    let priority = domain::Priority::new(4).map(|p| p.get());
    println!("{priority:?}");

    // All three flags can be true at once.
    let broken = JobState {
        is_running: true,
        is_done: true,
        is_cancelled: true,
        error: None,
    };
    println!(
        "running={} done={} cancelled={} error={:?}",
        broken.is_running, broken.is_done, broken.is_cancelled, broken.error
    );
}
