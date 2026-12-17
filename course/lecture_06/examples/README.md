# Lecture 6 · Error handling examples

Run these commands from the lecture directory.

```sh
cargo run --example slides
cargo run --example import_errors
```

`slides` follows slides 9–14 and 19. It parses a priority with `match` and
`?`, converts a parse error with `From`, and compares a manual error type with
one derived using `thiserror`. The file example prints the path and its I/O
cause. The module example shows which fields and functions a caller can access.
The same demo also runs with `cargo run --manifest-path examples/Cargo.toml`.

`import_errors` applies the proposed API on slide 33 to the three-column
practice file. For line 11 it prints `NotANumber` with the field `priority` and
value `high`. The value `11` on line 23 parses successfully and produces
`Invalid(PriorityOutOfRange(11))`. Lines 78 and 91 produce `FieldCount(2)` and
`FieldCount(4)`. Run its variant and message assertions with
`cargo test --example import_errors`.

## Compiler examples

Compile an individual file to see the diagnostic at the expression that causes it.

```sh
rustc --edition=2024 examples/compile-errors/missing_from.rs
rustc --explain E0277
```

| File in `compile-errors/` | Diagnostic | What Rust detects |
| --- | --- | --- |
| `question_in_unit.rs` | `E0277` | The enclosing function returns `()` and cannot propagate an I/O error with `?`. |
| `missing_from.rs` | `E0277` | The question mark needs a conversion from `ParseIntError` to `ImportError`. |
| `private_fn.rs` | `E0603` | Code outside the module calls its private validation function. |

## Runtime examples

Compile each program, then run it separately to inspect its exit status.

```sh
mkdir -p target
rustc --edition=2024 examples/runtime/unwrap_panic.rs -o target/unwrap_panic
rustc --edition=2024 examples/runtime/main_result.rs -o target/main_result
```

| Command | Expected result |
| --- | --- |
| `./target/unwrap_panic` | Unwrapping the invalid priority `high` panics, with exit code 101. |
| `./target/main_result` | When `missing/jobs_import_practice.csv` is absent, `main -> Result` prints the debug form of the I/O error and exits with code 1. |
