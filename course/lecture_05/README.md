# Lecture 5 · Structs, enums, and the job lifecycle

This is the homework solution from slides 32–33 and the starting point for lecture 6.
`NewJob::new` checks the input, then `Job::new` assigns a UUID and records
`JobEvent::Created`. Each successful transition adds one event to the history.
The transitions follow the table on slide 21.

| Current status | Method | Next status |
| --- | --- | --- |
| `Pending` or `Failed` | `start(worker)` | `Running { worker }`, with one more attempt |
| `Running` | `succeed()` | `Succeeded` |
| `Running` | `fail(error)` | `Failed` while attempts remain, otherwise `DeadLettered` |
| `Pending` or `Failed` | `cancel()` | `Cancelled` |

## CSV input

The bundled [jobs_import_practice.csv](jobs_import_practice.csv) has three fields per
row in the order `kind,priority,max_attempts`. It has no header and begins with these jobs.

```csv
email_send,5,3
report_generation,8,2
webhook_delivery,10,5
```

The importer trims each field and skips blank lines. The kind must contain text,
priority ranges from 0 to 10, and the attempt limit ranges from 1 to 255. Both
ranges include their endpoints. Errors show the physical line number, counting
from 1. Repeated rows stay in file order. Each gets its own UUID when the queue
creates a `Job`.

## Examples

Run these commands from the lecture directory.

```sh
cargo run -- email_send
cargo run -- preview jobs_import_practice.csv
cargo run -- find jobs_import_practice.csv email_send
cargo run -- run jobs_import_practice.csv
cargo run --example slides
cargo run --example lifecycle
cargo test
```

- `preview` accepts 90 of the 100 nonblank rows and reports 10 errors.
- `find` lists 9 `email_send` rows. The first job with the highest priority is
  `webhook_delivery` (10).
- `run` finishes 81 jobs successfully and sends 9 to `DeadLettered`, using 109
  attempts in total. An `image_resize` job times out on its first attempt. A
  `report_generation` job fails with `template not found` on every attempt.

```rust
use job_queue::job::{Job, JobEvent, JobStatus, NewJob, WorkerId};

let request = NewJob::new("email_send", 5, 3).unwrap();
let mut job = Job::new(request);
assert_eq!(job.succeed().unwrap_err().from, "pending");
let worker = WorkerId::generate();
job.start(worker).unwrap();
assert_eq!(job.status(), &JobStatus::Running { worker });
job.succeed().unwrap();
assert_eq!(job.status(), &JobStatus::Succeeded);
assert_eq!(job.history(), &[
    JobEvent::Created,
    JobEvent::Started { worker, attempt: 1 },
    JobEvent::Succeeded,
]);
```

The [slide examples](examples/README.md) can also be run with
`cargo run --manifest-path examples/Cargo.toml`.
