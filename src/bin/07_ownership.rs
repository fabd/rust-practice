use rust_practice::print_tag;
fn main() {
    print_tag("Cloning");
    let original = String::from("draft");
    let mut copy = original.clone();
    copy.push_str(" v2");
    println!("{original} / {copy}");

    // arr2 is not Copy, array not made of Copy types
    print_tag("Test 2");
    let arr = [String::from("1"), String::from("2")];
    let arr2 = arr;
    println!("arr = {arr2:?}");

    //
    print_tag("References and borrowing");
    let phrase = String::from("Borrow checker");
    let vowels = count_vowels(&phrase);
    println!("{phrase} has {vowels} vowels");

    // count_vowels(&str) accepts a string literal, &String and string slice
    let c = count_vowels("string literal");
    println!("\"string literal\" = {c} vowels");

    let ptrp = &phrase;
    let xx = (*ptrp).chars();
    println!("ptrp.chars = {:?}", xx);

    //
    print_tag("Mutable references");
    let mut score = 75;
    add_bonus(&mut score);

    let mut headline = String::from("Breaking news");
    shorten(&mut headline);

    println!("{score} {headline}");

    // String and &str
    let mut coolstr = "cooltool".to_string();
    coolstr.push('🌸');
    println!("coolstr = {coolstr:?}");

    // String to &str
    let name = String::from("Fabrice");
    let name_str = name.as_str();
    println!(
        "String to &str {:p} vs {:p}",
        name.as_ptr(),
        name_str.as_ptr()
    );
    println!("same buffer? {}", name.as_ptr() == name_str.as_ptr());

    print_tag("&String as argument");
    let owned = String::from("Grace Brewster Hopper");
    println!("{}", initials(&owned));
    println!("{}", initials("Ada Lovelace"));

    print_tag("Bytes and characters");
    let word = "naïve";
    println!("{word} is {} bytes", word.len());
    for c in word.chars() {
        print!("[{c}]");
    }
    println!();
}

fn initials(full_name: &str) -> String {
    let mut result = String::new();
    for word in full_name.split_whitespace() {
        if let Some(first) = word.chars().next() {
            result.push(first);
        }
    }
    result
}

fn count_vowels(text: &str) -> usize {
    let mut count = 0;
    for c in text.chars() {
        if "aeiouAEIOU".contains(c) {
            count += 1;
        }
    }
    count
}

fn add_bonus(score: &mut u32) {
    *score += 10;
}

fn shorten(text: &mut String) {
    text.truncate(5);
}
