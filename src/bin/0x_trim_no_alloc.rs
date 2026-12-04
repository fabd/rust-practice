// trim() does not allocate new memory, it just walks past the leading whitespace,
// stops before the trailing whitespace, and hands back
// {ptr: original_ptr + 2, len: 2}.

fn main() {
    let original = "  42  ";
    let trimmed = original.trim();

    println!(
        "original: ptr={:p} len={}",
        original.as_ptr(),
        original.len()
    );
    println!("trimmed : ptr={:p} len={}", trimmed.as_ptr(), trimmed.len());
    println!(
        "offset  : {} bytes",
        trimmed.as_ptr() as usize - original.as_ptr() as usize
    );

    // By contrast, these MUST allocate - the result is not a substring.
    let owned = original.to_uppercase();
    println!(
        "upper   : ptr={:p}  <- different region entirely",
        owned.as_ptr()
    );
}
