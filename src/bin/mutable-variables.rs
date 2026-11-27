pub fn mutating_variables() -> String {
    // 1. Declare a mutable variable `text` with value "hello"
    let mut text = String::from("hello");
    text = String::from("lolcat");

    // 2. Call `mutates_value` with a mutable reference to `text`
    //    &T       shared reference, immutable reference
    //    &mut T   mutable reference, exclusive reference
    mutates_value(&mut text);

    // 3. Return the value of `text` as a String
    return text;
}

// Do not change this function
pub fn mutates_value(value: &mut String) {
    *value = String::from("bye")
}

fn main() {
    mutating_variables();
}