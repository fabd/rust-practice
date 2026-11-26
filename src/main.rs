use std::cmp::Ordering;
use std::{io, process::exit};

use rand::prelude::*;

fn main() {
    println!("Guess the number!");

let pi = 3.14159265;
  println!("pi = {:?}", pi);
    println!("{:.2}", pi);
    println!("[{:>10}]", "rust");
    println!("[{:<6}]", "rust");
    println!("[{:^6}]", "rust");
    println!("[{:05}]", 42);
    exit(0);


    let secret_number = rand::rng().random_range(1..=100);

    println!("The secret number is: {secret_number}");

    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");

    let guess: u32 = match guess.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            eprintln!("[31mPlease type a number![0m");
            exit(1);
        }
    };

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
    }
}
