# Rust Practice

Very simple testing ground for learning Rust.

Exercises from e.g. https://www.rustfinity.com/learn/rust-fundamentals/

Cargo looks for binaries in `src/bin/*.rs` automatically and
names each one after its file, so every exercise is a standalone `fn main()`.

- no need to add a `[[bin]]` entry for each exercise
- no need for a `Cargo.toml` per-exercise
- one shared `target/` cache.
- each exercise in `src/bin/` has access to the crates listed in `[dependencies]`

Because there are several binaries, plain `cargo run` will complain "could not determine which binary to run".

Use the `lesson` to run an exercise:

```sh
./lesson                    # list the lessons in src/bin/
./lesson mutability         # cargo run --quiet --bin mutability
./lesson mutability -- arg  # pass arg through to the lesson
```
