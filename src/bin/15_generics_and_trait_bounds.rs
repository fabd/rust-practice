use rust_practice::print_tag;

fn first_and_last_i32(items: &[i32]) -> (i32, i32) {
    (items[0], items[items.len() - 1])
}

fn first_and_last_char(items: &[char]) -> (char, char) {
    (items[0], items[items.len() - 1])
}

fn swap_pair<T>(pair: (T, T)) -> (T, T) {
    let (a, b) = pair;
    (b, a)
}

fn tag<K, V>(key: K, value: V) -> (K, V) {
    (key, value)
}

// -----------------------------------------------------------------

#[derive(Debug)]
struct Range<T> {
    low: T,
    high: T,
}

#[derive(Debug)]
enum Reading<T> {
    Value(T),
    Missing,
}

// ----------------------------------------------------------------

struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Stack { items: Vec::new() }
    }

    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    fn size(&self) -> usize {
        self.items.len()
    }
}

impl Stack<f64> {
    fn total(&self) -> f64 {
        let mut sum = 0.0;
        for item in &self.items {
            sum += item;
        }
        sum
    }
}

// ------------------------------------------------------------------------

fn is_between<T: PartialOrd>(value: T, low: T, high: T) -> bool {
    value >= low && value <= high
}

trait Shape {
    fn area(&self) -> f64;
}

struct Square {
    side: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

fn total_area<T: Shape>(shapes: &[T]) -> f64 {
    let mut sum = 0.0;
    for shape in shapes {
        sum += shape.area();
    }
    sum
}

// -------------------------------------------------------------------------
use std::fmt::Display;
fn announce_twice<T: Display + Clone>(item: T) -> (T, T) {
    println!("got {item}");
    (item.clone(), item)
}

use std::fmt::Debug;
fn report<K, V>(key: K, values: &[V]) -> String
where
    K: Display,
    V: Debug + Eq,
{
    let first = &values[0];
    let mut same = true;
    for value in values {
        if value != first {
            same = false;
        }
    }

    format!("{key}: {values:?}, all equal: {same}")
}

// ------------------------------------------------------------------

#[derive(Debug)]
struct Rgb {
    red: u8,
    green: u8,
    blue: u8,
}

impl From<(u8, u8, u8)> for Rgb {
    fn from(parts: (u8, u8, u8)) -> Self {
        Rgb {
            red: parts.0,
            green: parts.1,
            blue: parts.2,
        }
    }
}

impl From<u32> for Rgb {
    fn from(hex: u32) -> Self {
        Rgb {
            red: (hex >> 16) as u8,
            green: (hex >> 8) as u8,
            blue: hex as u8,
        }
    }
}

// ------------------------------------------------------------------

struct Label {
    text: String,
}

impl Label {
    fn new(text: impl Into<String>) -> Self {
        Label { text: text.into() }
    }
}

// -------------------------------------------------------------------

fn average<T: AsRef<[u32]>>(scores: T) -> f64 {
    let scores = scores.as_ref();
    let mut sum = 0;
    for score in scores {
        sum += score;
    }
    sum as f64 / scores.len() as f64
}

// ---------------------------------------------------------------------

fn countdown(from: u32) -> impl Iterator<Item = u32> {
    (1..=from).rev()
}

fn status(online: bool) -> impl Display {
    if online { "online" } else { "offline" }
}

fn main() {
    // Generic functions
    print_tag("Generic functions");
    println!("{:?}", first_and_last_i32(&[4, 8, 15, 16]));
    println!("{:?}", first_and_last_char(&['r', 'u', 's', 't']));

    println!("{:?}", swap_pair((1, 2)));
    println!("{:?}", swap_pair(("left", "right")));
    println!("{:?}", swap_pair((true, false)));

    // A function can have several type parameters
    let entry = tag("port", 8080);
    println!("{} = {}", entry.0, entry.1);

    // Generic structs and enums
    print_tag("Generic structs and enums");
    let ages = Range { low: 18, high: 65 };
    let prices = Range {
        low: 9.99,
        high: 24.5,
    };
    let letters = Range {
        low: 'a',
        high: 'f',
    };
    println!("{ages:?}");
    println!("{prices:?}");
    println!("{} to {}", letters.low, letters.high);

    let readings = [Reading::Value(21.5), Reading::Missing];
    println!("{readings:?}");

    // Methods on generic types
    print_tag("Methods on generic types");
    let mut plates = Stack::new();
    plates.push("blue");
    plates.push("red");
    println!("{} plates", plates.size());
    println!("{:?}", plates.pop());

    let mut numbers: Stack<u64> = Stack::new();
    numbers.push(7);
    println!("{:?} {:?}", numbers.pop(), numbers.pop());

    // Write methods for one concrete type only
    let weights = Stack {
        items: vec![1.5, 2.25, 0.25],
    };
    println!("{}", weights.total());

    // Trait bounds
    // A trait bound narrows T down to the types that implement a trait, and in
    //  return lets you use that trait's methods and operators.
    print_tag("Trait bounds");
    println!("{}", is_between(7, 1, 10));
    println!("{}", is_between(0.5, 1.0, 2.0));
    println!("{}", is_between("kiwi", "apple", "mango"));

    // Bounds work the same way with your own traits.
    let tiles = [Square { side: 1.0 }, Square { side: 2.0 }];
    println!("{}", total_area(&tiles));

    // Multiple bounds and where clauses
    print_tag("Multiple bounds and where clauses");
    let copies = announce_twice(String::from("ticket"));
    println!("{} {}", copies.0, copies.1);

    println!("{}", report("flags", &[true, true, true]));
    println!("{}", report(7, &['a', 'b']));

    // Converting with From and Into
    print_tag("Converting with From and Into");
    let sky = Rgb::from((135, 206, 235));
    let rust: Rgb = 0xB7410E.into(); // calls Rgb::from<u32>()
    println!("{sky:?}");
    println!("{} {} {}", rust.red, rust.green, rust.blue);

    // Into shines as a bound
    print_tag("Into shines as a bound");
    let from_literal = Label::new("Save");
    let owned = String::from("Cancel");
    let from_string = Label::new(owned);
    println!("{} {}", from_literal.text, from_string.text);

    // Borrowing with AsRef
    print_tag("Borrowing with AsRef");
    let week = vec![70, 85, 90];
    println!("{:.1}", average(&week));
    println!("{:.1}", average([60, 80]));
    println!("{:.1}", average(week));

    // impl Trait in return position
    print_tag("impl Trait in return position");
    for n in countdown(3) {
        println!("{n}");
    }
    println!("server is {}", status(true));
}
