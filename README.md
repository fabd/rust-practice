# Rust Practice

Simple testing ground for learning Rust.

Exercises from e.g. https://www.rustfinity.com/learn/rust-fundamentals/

This repo contains my own exercises. If you'd like to use it, simply clone the repo and delete all the `*.rs` files in `src/bin/`, as well as `src/lib.rs` to start over.

## Writing exercises & running them

Write exercises in `src/bin/`. Every exercise is a standalone `fn main()`:

```rust
// src/bin/example.rs
fn main() {
    let mut greeting = String::from("Hello");
    greeting.push_str(", Popeye");
    greeting.push('!');
    println!("{greeting}");
}
```

Use `lesson` to compile and run an exercise:

```sh
./lesson                 # list the lessons in src/bin/
./lesson example         # cargo run --quiet --bin mutability
./lesson example -- arg  # pass arg through to the lesson
```

## Sharing functions between exercises

Write functions in `src/lib.rs`, use the `pub` keyword:

```rust
// src/lib.rs
const T_YELLOW_TAG: &str = "\x1b[30;43m";
const T_RESET: &str = "\x1b[0m";
pub fn print_tag(message: &str) {
    println!("\n  {T_YELLOW_TAG} {message} {T_RESET}");
}
```

Import into an exercise:

```rust
// note `rust_practice` is the package name in Cargo.toml (with - replaced by _)
use rust_practice::print_tag;

fn main() {
  print_tag("Strings");
}
```

## Checking the compiled assembler code

Use `tools/compile_to_asm`, it outputs to `__asm.s` (which is .gitignore'd).

You can study in depth and even ask Claude to explain how the asm line by line matches the Rust code!

```bash
# output every function into __asm.s
tools/compile_to_asm src/bin/file.rs

# output the asm of just one function
tools/compile_to_asm src/bin/file.rs add_bonus

# the release build will inline some functions, use --dev to prevent it
tools/compile_to_asm src/bin/file.rs add_bonus --dev

# add comments which match the Rust source code line to the asm code
tools/compile_to_asm src/bin/file.rs add_bonus --dev --rust
```

## VS Code Setup

Extensions:

- 📦 **rust-analyzer** : the main Rust language extension, code completion, docs etc.\
Note `.vscode/settings.json` makes **rust-analyzer** replace `cargo check` with `cargo clippy`, which is a superset - all the normal compiler errors plus clippy's ~750 extra style/correctness lints.
- 📦 **x86 and x86_64 Assembly** : syntax highlighting for asm outputs
- 📦 NASM Code Lens



## F.A.Q

💡 Cargo looks for binaries in `src/bin/*.rs` automatically and names each one after its file, so:

- no need for a `Cargo.toml` per-exercise
- no need to add a `[[bin]]` entry for each exercise
- one shared `target/` cache.
- each exercise in `src/bin/` has access to the crates listed in `[dependencies]`

⚠️ Because there are several binaries, plain `cargo run` will complain "could not determine which binary to run". Use the `lesson` script.
