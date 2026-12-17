# Lecture 5 · Structs and pattern matching

The slide demo builds named, tuple, and unit structs, matches the six job statuses,
and drains a queue with `while let`. It also shows how a private field lets the
`Priority` constructor enforce its range.

Run `cargo run` from this directory, or `cargo run --example slides` from the lecture
directory. For example, the status loop prints the worker for a running job and the
reason for a failed job. The priority constructor accepts `0..=10` and rejects `11`.

From the lecture directory, `cargo run --example lifecycle` uses the homework
library to run the `image_resize,4,3` job from the practice CSV. Its history
records `Created`, `Started`, `Failed`, `Started`, and `Succeeded` in that order.

## Compiler examples

Each file in `compile-errors/` demonstrates one diagnostic from the slides. Compile
one individually to see which expression the compiler highlights.

```sh
rustc --edition 2024 compile-errors/non_exhaustive.rs
rustc --explain E0004
```

| File | Code | What Rust detects |
| --- | --- | --- |
| `newtype_swap.rs` | `E0308` | The job and worker IDs were passed in reverse order. |
| `non_exhaustive.rs` | `E0004` | The match on `JobStatus` omits `Cancelled`. |
| `private_ctor.rs` | `E0603` | Code outside the module tries to call the private tuple constructor. |
| `private_field.rs` | `E0616` | Code outside the module tries to write the private priority field. |
