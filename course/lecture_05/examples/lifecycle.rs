use job_queue::job::{Job, NewJob, TransitionError, WorkerId};

/// Runs a job through a retry and prints the events recorded by the homework API.
fn main() -> Result<(), TransitionError> {
    let request = NewJob::new("image_resize", 4, 3).expect("valid example request");
    let mut job = Job::new(request);
    let worker = WorkerId::generate();

    job.start(worker)?;
    job.fail("timeout")?;
    job.start(worker)?;
    job.succeed()?;

    for event in job.history() {
        println!("{event:?}");
    }
    Ok(())
}
