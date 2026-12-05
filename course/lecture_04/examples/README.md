# Lecture 4 · Lifetime examples

The CSV view borrows the `kind`, `priority`, and `max_attempts` fields directly from
one input line. The search borrows the first row with the requested priority. The size
demonstration accepts an owned string and a string literal under a `'static` bound
and prints the size of each value in bytes.

## Examples

Run the demonstration from this directory.

```sh
cargo run
```

Compile a file in `compile-errors/` on its own to inspect the borrow highlighted
by the compiler. For example, the two-input search needs an explicit output lifetime.

```sh
rustc --edition=2024 compile-errors/two_inputs.rs
rustc --explain E0106
```

| File in `compile-errors/` | Error | Reason |
| --- | --- | --- |
| `dangling.rs` | `E0597` | A reference is read after its owner goes out of scope. |
| `return_local.rs` | `E0106` | A returned string slice has no input lifetime to inherit. |
| `return_local_a.rs` | `E0515` | The returned reference points into a local string dropped on return. |
| `two_inputs.rs` | `E0106` | Two input borrows make the elided return lifetime ambiguous. |
| `bad_tie.rs` | `E0597` | The search ties returned rows to a shorter-lived filter string. |
| `longer.rs` | `E0597` | A result that could borrow either input is used after one input is dropped. |
| `static_bound.rs` | `E0597` | Borrowing a local string fails a `'static` bound. |
| `thread_spawn.rs` | `E0373` | A spawned closure borrows a local string that the thread could outlive. |
