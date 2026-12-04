fn main() {
    // 1. char is always a Unicode scalar value
    let c = 'é';
    println!(
        "char 'é' = U+{:04X}, size_of::<char>() = {}",
        c as u32,
        std::mem::size_of::<char>()
    );

    // 2. Any char can be pushed into a String (UTF-8) - no failure possible
    let mut s = String::new();
    for c in ['A', 'é', '€', '🦀'] {
        s.push(c);
    }
    println!("bytes = {:02x?}", s.as_bytes());
    println!("s.len() = {} bytes, chars = {}", s.len(), s.chars().count());

    // 3. Reading back out always yields a char - no failure possible
    for (i, c) in s.char_indices() {
        println!(
            "  byte {} -> {:?} U+{:04X} ({} bytes utf8)",
            i,
            c,
            c as u32,
            c.len_utf8()
        );
    }

    // 4. The surrogate hole: these u32 are NOT scalar values
    println!("from_u32(0xD800) = {:?}", char::from_u32(0xD800));
    println!("from_u32(0x10FFFF) = {:?}", char::from_u32(0x10FFFF));
    println!("from_u32(0x110000) = {:?}", char::from_u32(0x110000));

    // 5. One scalar value -> three UTF-8 bytes, bit by bit
    let euro = '€';
    let code = euro as u32;
    let mut buf = [0u8; 4];
    let bytes = euro.encode_utf8(&mut buf).as_bytes();

    println!("\n'{euro}' = U+{:04X} = {} decimal", code, code);
    println!("  scalar bits: {:016b}", code);
    println!("  utf8 bytes : {:02x?} = {} bytes", bytes, bytes.len());
    // the 3-byte form is 1110xxxx 10xxxxxx 10xxxxxx: 4 + 6 + 6 = 16 payload bits,
    // which is exactly where the 16 bits above go
    for b in bytes {
        println!("    {:#04x} = {:08b}", b, b);
    }
}
