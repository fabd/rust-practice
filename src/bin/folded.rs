// compile to ASM >>> folded.s
//   rustc -O --emit asm -o folded.s src/bin/folded.rs

const GREETING: &str = "Hi";

#[inline(never)]
pub fn how_long() -> usize {
    GREETING.len() // no runtime read of any length field
}

#[inline(never)]
pub fn len_of(s: &str) -> usize {
    s.len() // length NOT known statically - must be loaded
}

fn main() {
    println!("{} {}", how_long(), len_of("Hi"));
}
