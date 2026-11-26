use std::cmp::Ordering;
use std::{io, process::exit};

fn main() {
    let mut greeting = String::from("Hello");
    greeting.push_str(", Popeye");
    greeting.push('!');
    println!("{greeting}");
}
