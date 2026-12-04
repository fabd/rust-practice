fn main() {
    // The literal's type decides the arithmetic width, just like choosing
    // a byte/word/longword opcode in assembler.
    let shifted = 1u64 << 40;
    println!("1u64 << 40 = {shifted}");

    // Method calls on literals need a type to resolve against.
    println!("7u8.pow(2) = {}", 7u8.pow(2));
    println!("7u8.leading_zeros() = {}", 7u8.leading_zeros());
    println!("7u32.leading_zeros() = {}  <- same value, different width", 7u32.leading_zeros());

    // Range endpoints: types the whole iterator.
    let v: Vec<u8> = (0u8..=4).collect();
    println!("{v:?}");

    // Underscores are allowed before the suffix, for readability.
    let big = 1_000_000u64;
    println!("{big}");
}
