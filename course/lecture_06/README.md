# Lecture 6 · Error handling and modules

This package continues lecture 5 with the live coding from slides 25–31.
`import` reads job requests from text, `search` and `query` borrow matching rows,
and `runner` executes the queue. The `job` module owns the transition rules.
At the CLI boundary, `error::AppError` turns validation, transition, and file
errors into messages. A file error retains its path and its original I/O cause.

## Run the CLI

Run these commands from the lecture directory.

```sh
cargo run -- create email_send
cargo run -- preview jobs_import_practice.csv
cargo run -- find jobs_import_practice.csv email_send
cargo run -- run jobs_import_practice.csv
```

The [practice CSV](jobs_import_practice.csv) starts with `email_send,5,3`. Each
nonblank line supplies `kind,priority,max_attempts`, starting on line 1. The
importer trims each field and keeps repeated rows in file order. Priorities run
from 0 to 10 and attempt limits from 1 to 255, inclusive.

| Command | Result on the practice data |
| --- | --- |
| `create email_send` | Prints the new job's UUID and kind. |
| `preview` | Accepts 90 of 100 records and reports 10 errors with physical line numbers. |
| `find` | Finds 9 `email_send` rows. The first job at the highest priority is `webhook_delivery` (10). |
| `run` | 81 jobs succeed and 9 reach `DeadLettered` in a total of 109 attempts. |

An incomplete command such as `cargo run -- preview` prints usage to stderr and
exits with code 1. With a missing file, `cargo run -- run missing.csv` reports
`cannot read missing.csv` followed by the OS error. For `cargo run -- create ""`
the message is `kind must not be empty`. Rejected CSV rows appear in the preview
report and parsing continues.

## Run the queue from Rust

The first attempt to resize an image times out. The runner moves the failed job
to the back of the queue and records the successful retry in its history.

```rust
use std::collections::VecDeque;
use job_queue::error::AppError;
use job_queue::job::{Job, JobStatus, NewJob, WorkerId};
use job_queue::runner::run_all;

let job = Job::new(NewJob::new("image_resize", 4, 3)?);
let done = run_all(VecDeque::from([job]), WorkerId::generate())?;
assert_eq!(done[0].status(), &JobStatus::Succeeded);
assert_eq!(done[0].attempts(), 2);
# Ok::<(), AppError>(())
```

## Examples and checks

```sh
cargo run --example slides
cargo run --example import_errors
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The slide 33 example classifies a row error by its variant and prints its message.
The standalone compiler and runtime examples show how Rust reports a missing
conversion, a visibility error, or a panic. [Example commands](examples/README.md)
