// rustc --edition 2024 newtype_swap.rs
// A stand-in for uuid::Uuid keeps this example runnable with rustc alone.
#[derive(Clone, Copy)]
struct Uuid(u128);

struct JobId(Uuid);
struct WorkerId(Uuid);

fn assign(job: JobId, worker: WorkerId) {
    let _ = (job.0, worker.0);
}

fn main() {
    let job_id = JobId(Uuid(1));
    let worker_id = WorkerId(Uuid(2));
    assign(worker_id, job_id); // E0308: the IDs are in reverse order.
}
