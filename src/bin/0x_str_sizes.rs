use std::mem::{align_of, size_of};
fn main() {
    // &str is NOT pointer to a String, it's a u8 pointer
    println!("&u32   = {} bytes  (just an address)", size_of::<&u32>());
    println!("&str   = {} bytes  (address + length)", size_of::<&str>());
    println!("String = {} bytes  (address + length + capacity)", size_of::<String>());

    println!("usize       = {} bytes (= pointer width)", size_of::<usize>());
    println!("*const u8   = {} bytes", size_of::<*const u8>());

    // length is not in the type, so 8 + 8 (ptr, len)
    println!("&str        = {} bytes, align {}", size_of::<&str>(), align_of::<&str>());
    println!("&[u8]       = {} bytes  <- same fat-pointer shape", size_of::<&[u8]>());

    // a thin pointer — because the length 2 is part of the type, known at compile time
    println!("&[u8; 2]    = {} bytes  <- length is in the TYPE, so thin", size_of::<&[u8; 2]>());

    // 257 would not fit: a u8 holds 0..=255, and the compiler rejects it outright
    let x: &[u8; 2] = &[255, 3];
    // indexing is an expression, so it cannot go inside the braces
    println!("x[0] = {}, x[1] = {}", x[0], x[1]);

    let str_hi = "Hi";
    println!("str_hi debug output: {:?}", str_hi.len());
}