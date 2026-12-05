# Lecture 4 · Lifetimes and task queries

Task searches borrow rows from an import report. A search string or filter can go out
of scope while its results are still in use, provided the task rows remain available.

## CSV input

The headerless file contains one task per nonblank line in `kind,priority,max_attempts`
order. The importer trims each field, requires a nonempty kind, and accepts integer
priorities from 0 through 10 and maximum attempt counts from 0 through 255. Repeated
jobs are kept in file order. Errors use the original one-based line numbers.

## Examples

Run these commands from the lecture directory.

```sh
cargo run -- email_send
cargo run -- preview jobs_import_practice.csv
cargo run -- find jobs_import_practice.csv email_send
```

The practice file yields 90 accepted tasks and 10 errors. The search uses [`by_kind`]
to list the nine `email_send` rows in file order. Across the entire import,
[`top_priority`] returns `webhook_delivery` as the first task with priority 10.

A query can combine an exact kind with inclusive numeric bounds.

```rust
use job_queue::preview;
use job_queue::query::{TaskQuery, run};

let report = preview("email_send,5,3\nemail_send,1,3");
let query = TaskQuery {
    kind: Some("email_send"),
    priority: Some(3..=5),
    ..TaskQuery::default()
};
let found = run(&query, &report.valid);
assert_eq!(found.len(), 1);
assert_eq!(found[0].priority, 5);
```

The lifetime demo shows how slices borrow from an input line.

```sh
cargo run --manifest-path examples/Cargo.toml
```
