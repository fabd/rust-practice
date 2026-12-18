use rust_practice::print_tag;

fn first_word(text: &str) -> &str {
    match text.split_once(' ') {
        Some((word, _)) => word,
        None => text,
    }
}

use std::collections::HashMap;

fn setting<'a>(map: &'a HashMap<String, String>, key: &str, fallback: &'a str) -> &'a str {
    match map.get(key) {
        Some(value) => value,
        None => fallback,
    }
}

struct Library {
    titles: Vec<String>,
}

impl Library {
    fn find(&self, prefix: &str) -> Option<&str> {
        for title in &self.titles {
            if title.starts_with(prefix) {
                return Some(title);
            }
        }
        None
    }
}

// -----------------------------------------------------------------------

#[derive(Debug)]
struct Record<'a> {
    name: &'a str,
    city: &'a str,
}

fn parse_record(line: &str) -> Option<Record<'_>> {
    let (name, city) = line.split_once(',')?;
    Some(Record {
        name: name.trim(),
        city: city.trim(),
    })
}

impl<'a> Record<'a> {
    fn name(&self) -> &str {
        self.name
    }

    fn city(&self) -> &'a str {
        self.city
    }
}

// -----------------------------------------------------------------------

struct Tally<'a> {
    counts: &'a mut Vec<u32>,
}

impl Tally<'_> {
    fn record(&mut self, bucket: usize) {
        if bucket >= self.counts.len() {
            self.counts.resize(bucket + 1, 0);
        }
        self.counts[bucket] += 1;
    }

    fn total(&self) -> u32 {
        self.counts.iter().sum()
    }
}

fn weekday_name(day: u8) -> &'static str {
    match day {
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        _ => "some other day",
    }
}

fn main() {
    // Lifetimes in function signatures
    print_tag("Lifetimes in function signatures");
    let sentence = String::from("borrow checker");
    let word = first_word(&sentence);
    println!("{word}");

    // With two reference parameters lifetime is no longer obvious
    let map = HashMap::new();
    let s_dark = "dark";
    let set = setting(&map, "theme", s_dark);
    println!("{}", set);

    // What an annotation means
    print_tag("What an annotation means");
    let map = HashMap::new();
    let chosen;
    {
        let fallback = String::from("dark");
        chosen = setting(&map, "theme", &fallback);
        // the lifetime of return value is tied to the lifetime of &fallback
        //  which ends here
    }
    //println!("{chosen}");

    // Lifetime elision
    print_tag("Lifetime elision");

    let library = Library {
        titles: vec![String::from("Dune"), String::from("Emma")],
    };

    let found = {
        let query = String::from("Em");
        library.find(&query)
    };
    println!("{found:?}");

    // Structs that hold references
    print_tag("Structs that hold references");
    let csv = String::from("Ada, London\nGrace, New York\nbroken line");

    let mut records = Vec::new();
    for line in csv.lines() {
        match parse_record(line) {
            Some(record) => records.push(record),
            None => println!("skipped: {line}"),
        }
    }
    println!("{records:?}");
    println!("{} lives in {}", records[1].name, records[1].city);

    // Methods on a struct with a lifetime
    print_tag("Methods on a struct with a lifetime");
    let line = String::from("Ada,London");
    let (name, city) = line.split_once(',').unwrap();

    let first_name;
    let city_name;
    {
        let record = Record { name, city };
        first_name = record.name().to_string();
        city_name = record.city();
    }
    println!("{first_name} / {city_name}");

    // Structs that hold mutable references
    print_tag("Structs that hold mutable references");
    let mut counts = vec![0, 0];

    let mut tally = Tally {
        counts: &mut counts,
    };
    tally.record(0);
    tally.record(3);
    tally.record(3);
    println!("total: {}", tally.total());

    counts.push(10);
    println!("{counts:?}");

    // 'static : valid for the whole run of the program
    print_tag("'static'");
    let name;
    {
        let day = 2;
        name = weekday_name(day);
    }
    println!("{name}");
}
