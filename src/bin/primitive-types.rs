const T_YELLOW_TAG: &str = "\x1b[30;43m";
const T_RESET: &str = "\x1b[0m";

fn print_tag(message: &str) {
    println!("\n  {T_YELLOW_TAG} {message} {T_RESET}");
}

fn main() {
    println!("u8:  {} to {}", u8::MIN, u8::MAX);
    println!("i8:  {} to {}", i8::MIN, i8::MAX);
    println!("i32: {} to {}", i32::MIN, i32::MAX);

    let population = 8_100_000_000_u64;

    // a literal suffix: it types the literal itself.
    // The binding's type then follows by inference.
    let _small = 7u8;

    // a binding annotation: the binding is u8, and the literal infers from it.
    let small: u8 = 7;

    let testb = 'é' as u8;
    println!(" 'é' as u8 = {testb}   'é' as u32 = {}", 'é' as u32);

    let mask = 0xff;
    let flags = 0b1010_0001;
    let permissions = 0o755;
    let letter = b'R';
    println!("{population} {small} {mask} {flags} {permissions} {letter}");

    // Rust has no \e escape (that is a bash / GNU C extension); ESC is 0x1B
    print_tag("FLOATS");
    let price = 19.99;
    let ratio: f32 = 0.75;
    let distance = 1.5e3;
    let whole = 4.0;
    println!("{price} {ratio} {distance} {whole}");

    let sum = 0.1 + 0.2;
    println!("{sum}");
    println!("{}", sum == 0.3);

    print_tag("Booleans");
    let age = 17;
    let has_permission = true;

    let is_adult = age >= 18;
    let can_enter = is_adult || has_permission;
    let is_minor = !is_adult;
    println!("adult: {is_adult}, can enter: {can_enter}, minor: {is_minor}");

    print_tag("Chars");
    let letter = 'z';
    let digit = '7';
    let crab = '🦀';
    let accented = 'é';
    println!("{letter} {digit} {crab} {accented}");
    println!("{}", digit.is_ascii_digit());
    println!("{}", letter.to_ascii_uppercase());
    println!("{}", std::mem::size_of::<char>());

    print_tag("Numbers");
    let x: i32 = -128;
    let y: f64 = 2.0;
    println!("{} {}", x.unsigned_abs(), x.pow(2));
    println!("{} {:.3}", y.sqrt(), y.powf(0.5));
    println!("{} {}", 7.5_f64.floor(), 7.5_f64.round());
    println!("{}", 3.max(8));

    let code = 'A' as u32;
    let next = (code + 1) as char;
    println!("{code} {next}");
}
