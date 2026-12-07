use rust_practice::print_tag;
use std::fmt;
use std::collections::HashMap;

#[derive(Debug)]
enum UsernameError {
    TooShort,
    BadChar(char),
}

fn check_username(name: &str) -> Result<String, String> {
    if name.len() < 3 {
        return Err(format!("{name:?} is too short"));
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(format!("{name:?} may only use letters and digits"));
    }
    Ok(name.to_lowercase())
}

fn check_username_err(name: &str) -> Result<String, UsernameError> {
    if name.len() < 3 {
        return Err(UsernameError::TooShort);
    }
    if let Some(bad) = name.chars().find(|c| !c.is_ascii_alphanumeric()) {
        return Err(UsernameError::BadChar(bad));
    }
    Ok(name.to_lowercase())
}

impl fmt::Display for UsernameError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            UsernameError::TooShort => write!(f, "username is too short"),
            UsernameError::BadChar(c) => write!(f, "{c:?} is not allowed"),
        }
    }
}

impl std::error::Error for UsernameError {}

fn main() {
    // Result<T, E>
    print_tag("Result<T, E>");
    let _good: Result<u8, String> = Result::Ok(1);
    let _bad: Result<u8, String> = Result::Err(String::from("nope"));

    // parse can't know in advance whether the text is a number, so it returns a
    // Result:
    let inputs = ["42", "-7", "forty", "300"];
    for input in inputs {
        match input.parse::<u8>() {
            Ok(number) => println!("{input:?} is {number}"),
            Err(error) => println!("{input:?} failed: {error}"),
        }
    }

    // Returning a Result
    print_tag("Returning a Result");
    for name in ["Ferris", "al", "crab!"] {
        match check_username(name) {
            Ok(clean) => println!("welcome, {clean}"),
            Err(reason) => println!("rejected: {reason}"),
        }
    }

    // Custom error types
    for name in ["Ferris", "al", "crab!"] {
        match check_username_err(name) {
            Ok(clean) => println!("welcome, {clean}"),
            Err(UsernameError::TooShort) => println!("{name}: pick a longer name"),
            Err(UsernameError::BadChar(c)) => println!("{name}: remove the {c:?}"),
        }
    }

    // Error types in Rust usually go one step further and implement two traits:
    // Display, which says how to print the error for a person, and
    // std::error::Error, which marks the type as an error so it works with the
    // rest of the error-handling ecosystem.
    let errors = [UsernameError::TooShort, UsernameError::BadChar('!')];
    for error in errors {
        println!("error: {error}");
    }

    // Helper methods on Result
    print_tag("Helper methods on Result");
    let good: Result<u32, String> = "251".parse::<u32>().map_err(|e| e.to_string());
    let bad: Result<u32, String> = "2x0".parse::<u32>().map_err(|e| e.to_string());

    println!("{} {}", good.is_ok(), bad.is_err());
    println!("{}", bad.clone().unwrap_or(0));
    println!("{:?}", good.clone().map(|ms| ms * 1000));
    println!("{bad:?}");

    let halved = good.and_then(|n| {
        if n % 2 == 0 {
            Ok(n / 2)
        } else {
            Err(String::from("odd"))
        }
    });
    println!("{halved:?}");

    // Converting between Option and Result
    print_tag("Converting between Option and Result");

    // ok() : Use it when you don't care why something failed, only whether it did
    let width: Option<u32> = "640".parse().ok();
    let height: Option<u32> = "tall".parse().ok();
    println!("{width:?} {height:?}");

    // ok_or(error)
    print_tag("ok_or(error) ok_or_else(func)");
    let prices = HashMap::from([("coffee", 3), ("tea", 2)]);

    let coffee: Result<&i32, String> = prices.get("coffee").ok_or(String::from("no coffee"));
    println!("{coffee:?}");

    let item = "cocoa";
    let cocoa = prices
        .get(item)
        .ok_or_else(|| format!("{item} is not on the menu"));
    println!("{cocoa:?}");
}
