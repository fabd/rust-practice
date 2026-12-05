// A HashMap<K, V> maps keys of type K to values of type V. Each key appears at
// most once, and finding the value for a key is fast no matter how big the map
// gets. It isn't in the prelude, so bring it into scope with use:

use std::collections::{BTreeMap, HashMap, HashSet};

use rust_practice::print_tag;

struct Account {
    owner: String,
    balance: i64,
}

fn main() {
    let mut capitals = HashMap::new();
    capitals.insert("France", "Paris");
    capitals.insert("Japan", "Tokyo");
    capitals.insert("Kenya", "Nairobi");

    println!("{} countries", capitals.len());

    if let Some(city) = capitals.get("Japan") {
        println!("the capital of Japan is {city}");
    }

    match capitals.get("Peru") {
        Some(city) => println!("the capital of Peru is {city}"),
        None => println!("no entry for Peru"),
    }

    println!("has Kenya? {}", capitals.contains_key("Kenya"));

    let removed = capitals.remove("France");
    println!("removed {removed:?}, {} left", capitals.len());

    // Inserting overwrites
    print_tag("Inserting overwrites");
    let mut stock = HashMap::new();

    let before = stock.insert("apples", 12);
    println!("first insert returned {before:?}");

    let before = stock.insert("apples", 30);
    println!("second insert returned {before:?}");

    // map[key] reads a value directly, like indexing a vector, and panics if
    // the key is missing. Prefer get unless the key is certain to be there.
    println!("apples in stock: {}", stock["apples"]);

    // Changing a value in place with get_mut()
    print_tag("Changing a value in place with get_mut()");
    let mut lives = HashMap::from([("mario", 3), ("luigi", 2)]);

    if let Some(count) = lives.get_mut("luigi") {
        *count += 1;
    }

    println!("luigi has {} lives", lives["luigi"]);

    // Iterating, and the order problem
    print_tag("Iterating, and the order problem");
    let heights = HashMap::from([("oak", 28), ("birch", 19), ("pine", 35)]);

    let mut names: Vec<&str> = heights.keys().copied().collect();
    names.sort();
    for name in names {
        println!("{name}: {} m", heights[name]);
    }

    // If the order matters, collect the keys and sort them, or use BTreeMap,
    // which has the same methods and always iterates in key order:
    let sorted = BTreeMap::from([("oak", 28), ("birch", 19), ("pine", 35)]);
    for (name, height) in &sorted {
        println!("{name} is {height} m tall");
    }

    // Owned keys and values
    print_tag("Owned keys and values");
    let mut accounts: HashMap<u32, Account> = HashMap::new();
    accounts.insert(
        7,
        Account {
            owner: String::from("Ada"),
            balance: 100,
        },
    );

    if let Some(account) = accounts.get_mut(&7) {
        account.balance -= 30;
    }

    let account = &accounts[&7];
    println!("{} has {}", account.owner, account.balance);

    // ...
    let mut emails: HashMap<String, String> = HashMap::new();

    let user = String::from("ferris");
    emails.insert(user, String::from("ferris@example.com"));
    // `user` has moved into the map.

    let address = emails.get("ferris");
    println!("{address:?}");

    // The entry API
    print_tag("The entry API");
    let rolls = [3, 6, 3, 1, 6, 3];
    let mut counts: HashMap<u8, u32> = HashMap::new();

    for roll in rolls {
        // or_insert(0) inserts 0 if the key is missing, then returns a &mut to the value,
        let count = counts.entry(roll).or_insert(0);
        *count += 1;
    }

    println!("three came up {} times", counts[&3]);
    println!("six came up {} times", counts[&6]);
    println!("one came up {} times", counts[&1]);

    // entry example 2
    let mut letters = HashMap::new();
    for ch in "a short treatise on fungi".chars() {
        letters.entry(ch).and_modify(|counter| *counter += 1).or_insert(1);
    }
    println!("letters = {letters:?}");
    let x_value = letters.get(&'x').copied().unwrap_or(0);
    println!("default value for letters.get('x') = {x_value:?}");
    let is_found = if let Some(val) = letters.get(&'f') { "it is is found" } else { "it is not found" };
    println!("is 'f' found in letters? {is_found:?}");

    // The value can be a collection too :
    let words = ["apple", "banana", "avocado", "blueberry", "cherry"];
    let mut by_letter: HashMap<char, Vec<&str>> = HashMap::new();

    for word in words {
        let first = word.chars().next().unwrap_or('?');
        by_letter.entry(first).or_default().push(word);
    }

    println!("a: {:?}", by_letter[&'a']);
    println!("b: {:?}", by_letter[&'b']);
    println!("c: {:?}", by_letter[&'c']);

    // HashSet, similar to Javascript Set ?
    print_tag("HashSet");
    let mut users: HashSet<u32> = HashSet::new();
    users.insert(34);
    users.insert(45);
    println!("users HashSet = {users:?}");
    println!("users.contains(34) {}", users.contains(&34));
}
