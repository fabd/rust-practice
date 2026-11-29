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

    let xx = phrase.chars();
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
