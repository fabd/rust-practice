use rust_practice::print_tag;

enum Jobx {
    Queued,
    Paused,
    Done,
}

fn describe(n: i32) -> &'static str {
    match n {
        0 => "zero",
        1 | 2 | 3 => "a few",
        4..=9 => "several",
        i32::MIN..=-1 => "negative",
        _ => "lots",
    }
}

fn quadrant(point: (i32, i32)) -> &'static str {
    match point {
        (0, 0) => "origin",
        (_, 0) | (0, _) => "on an axis",
        (x, y) if (x > 0) == (y > 0) => "first or third",
        _ => "second or fourth",
    }
}

// .....................................................

enum Reading {
    Temperature(f64),
    Humidity(u8),
    Offline,
}

fn alert(reading: &Reading) -> Option<String> {
    match reading {
        Reading::Temperature(t) if *t > 40.0 => Some(format!("too hot: {t}")),
        Reading::Temperature(t) if *t < 0.0 => Some(format!("freezing: {t}")),
        Reading::Humidity(h) if *h > 90 => Some(format!("damp: {h}%")),
        Reading::Offline => Some(String::from("sensor offline")),
        _ => None,
    }
}

// ..............................................................

fn label(age: u32) -> String {
    match age {
        0 => String::from("newborn"),
        teen @ 13..=19 => format!("teenager ({teen})"),
        n @ (1..=12 | 20..) => format!("{n} years old"),
    }
}

// ..............................................................

enum Shape {
    Circle { radius: f64 },
    Square(f64),
}

enum Item {
    Label(String),
    Sticker(Shape, u32),
}

fn price(item: &Item) -> u32 {
    match item {
        Item::Label(text) if text.is_empty() => 0,
        Item::Label(text) => 50 + text.len() as u32 * 10,
        Item::Sticker(Shape::Circle { radius }, count) if *radius > 5.0 => 300 * count,
        Item::Sticker(Shape::Circle { .. }, count) => 150 * count,
        Item::Sticker(Shape::Square(side), count) => *side as u32 * 40 * count,
    }
}

fn main() {
    // matches!
    print_tag("matches! macro");
    let jobs = [Jobx::Queued, Jobx::Paused, Jobx::Done];
    let active = jobs
        .iter()
        .filter(|job| matches!(job, Jobx::Queued | Jobx::Paused))
        .count();
    println!("{active} active");

    let done = matches!(jobs[2], Jobx::Done);
    println!("{done}");

    // More patterns > Literals, ranges and tuples
    print_tag("More patterns > Literals, ranges and tuples");
    for n in [0, 2, 7, -5, 100] {
        println!("{n}: {}", describe(n));
    }
    println!("{}", quadrant((3, 0)));
    println!("{}", quadrant((-2, -8)));
    println!("{}", quadrant((-2, 8)));

    // match guards
    print_tag("match guards");
    let readings = [
        Reading::Temperature(22.5),
        Reading::Temperature(-3.0),
        Reading::Humidity(95),
        Reading::Humidity(40),
        Reading::Offline,
    ];
    for r in &readings {
        if let Some(message) = alert(r) {
            println!("{message}");
        }
    }

    // Binding with @
    print_tag("Binding with @");
    for age in [0, 7, 16, 42] {
        println!("{}", label(age));
    }

    // Nested patterns
    print_tag("Nested patterns");
    let order = [
        Item::Label(String::from("fragile")),
        Item::Sticker(Shape::Circle { radius: 8.0 }, 2),
        Item::Sticker(Shape::Square(3.0), 5),
    ];
    for item in &order {
        println!("{}", price(item));
    }
}
