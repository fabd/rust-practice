use std::mem::size_of;
fn main() {
    println!("size_of::<char>()         = {}", size_of::<char>());
    println!("size_of::<Option<char>>() = {}  <- SAME, thanks to the niche", size_of::<Option<char>>());
    println!("size_of::<Option<u32>>()  = {}  <- u32 has no spare values", size_of::<Option<u32>>());
    println!("max char = U+{:04X}", char::MAX as u32);

    println!();
    for c in ['A', 'é', '€', '🦀'] {
        println!("{c}  U+{:04X}  char={} bytes  utf8={} bytes  {:02X?}",
                 c as u32, size_of::<char>(), c.len_utf8(),
                 c.to_string().as_bytes());
    }

    let c: u8 = '0' as u8;
    println!("let c: u8 = '0' as u8  =>  {c:?}");

    // let x: u32 = 42;
    // let sx = x.to_string();
    // println!("x en string = {} {}", sx, sx.len());

    println!();
    let s = "Aé€🦀";
    println!("s.chars() = {:?}   s[3] = {:?}", s.chars(), s.chars().nth(3));
 
    println!("{s:?}  .len() = {} bytes, .chars().count() = {}",
             s.len(), s.chars().count());
    println!("surrogate rejected: {:?}", char::from_u32(0xD800));
}