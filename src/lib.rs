//! Shared helpers for the lesson binaries in `src/bin/`.
// 
// Cargo auto-detects src/lib.rs as a library target, and every file in src/bin/
// automatically gets that library as an implicit dependency

const T_YELLOW_TAG: &str = "\x1b[30;43m";
const T_RESET: &str = "\x1b[0m";

/// Print a highlighted section heading.
pub fn print_tag(message: &str) {
    println!("\n  {T_YELLOW_TAG} {message} {T_RESET}");
}
