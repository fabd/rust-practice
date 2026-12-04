fn main() {
    let v: Vec<&str> = vec!["Mercury", "Venus", "Earth", "Mars", "Jupiter"];
    let s: &[&str] = &v[..];

    println!("address of the Vec STRUCT   : {:p}", &v as *const Vec<&str>);
    println!("address of the ELEMENTS     : {:p}", v.as_ptr());
    println!("slice's data pointer        : {:p}", s.as_ptr());
    println!("  -> slice data == Vec data : {}", v.as_ptr() == s.as_ptr());
    println!("  -> same as Vec struct?    : {}",
             &v as *const Vec<&str> as usize == v.as_ptr() as usize);

    println!("\nthe Vec struct's own 24 bytes (at the stack address):");
    let hdr = unsafe { std::slice::from_raw_parts(&v as *const Vec<&str> as *const u64, 3) };
    println!("  word0 (cap) = {}", hdr[0]);
    println!("  word1 (ptr) = {:#x}   <- this IS the heap address above", hdr[1]);
    println!("  word2 (len) = {}", hdr[2]);

    println!("\nelement data:");
    println!("  size_of::<&str>()        = {} (fat: ptr + len)", std::mem::size_of::<&str>());
    println!("  5 elements occupy        = {} bytes", 5 * std::mem::size_of::<&str>());
    println!("  size_of_val(s) [the [T]] = {}", std::mem::size_of_val(s));
    println!("  size_of::<&[&str]>()     = {} (the slice HANDLE)", std::mem::size_of::<&[&str]>());
}