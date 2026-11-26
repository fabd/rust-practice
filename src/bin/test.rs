fn main() {
    let temperature = 21;
    let temperature = temperature * 9 / 5 + 32;
    println!("{temperature}°F");
 
    let input = "  4x  ";
    let input = input.trim();
    let input: i32 = input.parse().unwrap_or(666);
    println!("{}", input + 1);
}