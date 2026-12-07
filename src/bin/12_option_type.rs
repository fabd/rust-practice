use rust_practice::print_tag;
use std::{collections::HashMap, ops::Mul};

fn divide(total: i32, parts: i32) -> Option<i32> {
    if parts == 0 {
        None
    } else {
        Some(total / parts)
    }
}

fn describe(parts: i32) -> String {
    let Some(share) = divide(100, parts) else {
        return String::from("can't split between nobody");
    };
    format!("everyone gets {share}")
}

fn main() {
    // Some or None
    let word = "😍ustacean";
    println!("{:?}", word.find('u'));
    println!("{:?}", word.find('z'));

    let temperatures = [18, 21, 17];
    println!("{:?}", temperatures.last());

    println!("{:?}", '7'.to_digit(10));
    println!("{:?}", 'x'.to_digit(10));

    let tickets: u8 = 3;
    println!("{:?}", tickets.checked_sub(5));

    // Returning an Option
    print_tag("Returning an Option");
    println!("{:?}", divide(12, 4));
    println!("{:?}", divide(12, 0));

    // Getting the value out of an Option
    print_tag("Getting the value out of an Option");
    match divide(9, 3) {
        Some(share) => println!("share: {share}"),
        None => println!("no share"),
    }

    if let Some(share) = divide(5, 0) {
        println!("share: {share}");
    } else {
        println!("nothing to share");
    }

    println!("{}", describe(4));
    println!("{}", describe(0));

    // With helper methods
    print_tag("With helper methods");
    let saved_volume: Option<u8> = None;
    let volume = saved_volume.unwrap_or(50);
    println!("volume: {volume}");

    let nickname: Option<String> = None;
    let shown = nickname.unwrap_or_default();
    println!("nickname: {shown:?}");

    let port: Option<u16> = Some(8080);
    println!("is set? {}", port.is_some());
    println!("is missing? {}", port.is_none());

    // why map for a single value?
    // - one line instead of four (using match, + handle None boilerplate)
    // - if the Option is None, the closure never runs at all
    let doubled = port.map(|p| p * 2);
    println!("doubled: {doubled:?}");

    // why map() : it can change the type  Option<u16> → Option<String>
    let port_name: Option<String> = port.map(|p| format!("port {p}"));
    println!("why Option::map() part 1 {port_name:?}");

    // map() : One trap worth knowing now
    let _bad: Option<Option<u16>> = port.map(|p| p.checked_mul(2)); // nested
    let _good: Option<u16> = port.and_then(|p| p.checked_mul(2)); // flattened

    let even = port.filter(|p| p % 2 == 0);
    println!("even: {even:?}");

    let label = port.map_or(String::from("default port"), |p| format!("port {p}"));
    println!("{label}");

    // multiple and_then() example
    let mut config: HashMap<&str, &str> = HashMap::new();
    config.insert("port", "35000");

    let doubled = config
        .get("port") // Option<&&str>
        .and_then(|s| s.parse::<u16>().ok()) // Option<u16>
        .and_then(|p| p.checked_mul(2)); // Option<u16>
    println!("Multiple and_then() result = {doubled:?}");

    // Option<&T>
    //  methods that return Option<&T>: a reference to the element, not a copy
    //  of it, since the element stays in the collection
    print_tag("Option<&T>");
    let lap_times = vec![61, 58, 63];
    let best: Option<&i32> = lap_times.iter().min();
    let best: Option<i32> = best.copied();
    println!("{best:?}");
 
    let riders = vec![String::from("Mo"), String::from("Lu")];
    let leader: Option<String> = riders.first().cloned();
    println!("{leader:?}");
}
