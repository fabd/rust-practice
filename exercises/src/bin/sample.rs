// run with
//   ./exercise sample
// or
//   ./exercise exercises/src/bin/sample.rs

fn main() {
    let n = 42u32;
    println!("sample exercise: {n} is {} bytes wide", size_of_val(&n));
}
