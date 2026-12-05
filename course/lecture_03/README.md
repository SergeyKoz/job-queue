# Lecture 3 · Ownership and borrowing

Job creation and CSV import demonstrate where a Rust program needs ownership. A new
job owns its kind and a version 4 UUID. An imported task owns the kind read from the
file. Counting tasks by kind borrows the names from those rows.

## CSV input

The headerless file contains one task per nonblank line in `kind,priority,max_attempts`
order. The importer trims each field, requires a nonempty kind, and accepts integer
priorities from 0 through 10 and maximum attempt counts from 0 through 255. Repeated
jobs are kept in file order. Errors use the original one-based line numbers.

## Examples

Run these commands from the lecture directory to create a job and inspect the practice file.

```sh
cargo run -- email_send
cargo run -- preview jobs_import_practice.csv
```

The practice file contains 100 nonblank rows. The report accepts 90 and flags 10.
For example, line 23 has priority `11` and line 34 has an empty kind.

For in-memory input, [`preview`] builds the report and [`count_by_kind`] groups its accepted rows.

```rust
use job_queue::{count_by_kind, preview};

let report = preview("cleanup,4,1\ncleanup,2,3");
assert_eq!(report.total, 2);
assert_eq!(count_by_kind(&report.valid).get("cleanup"), Some(&2));
```

The ownership demo prints the order in which local values are dropped.

```sh
cargo run --manifest-path examples/Cargo.toml
```
