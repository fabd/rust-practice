use rust_practice::print_tag;

// simple trait with method signature
trait Shape {
    fn area(&self) -> f64;

    // default method body
    fn name(&self) -> String {
        String::from("shape")
    }

    // default method can use other Traits methods
    fn summary(&self) -> String {
        format!("{} with area {:.1}", self.name(), self.area())
    }
}

struct Circle {
    radius: f64,
}

struct Square {
    side: f64,
}

struct Hexagon {
    side: f64,
}

// implement Trait for type
impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

impl Shape for Hexagon {
    fn area(&self) -> f64 {
        3.0 * 3.0_f64.sqrt() / 2.0 * self.side * self.side
    }
}

// use Trait as parameter
// fn paint_needed(shape: &impl Shape, coats: u32) -> f64 {
//     shape.area() * coats as f64 * 0.1
// }
fn paint_needed<T: Shape>(shape: &T, coats: u32) -> f64 {
    shape.area() * coats as f64 * 0.1
}

// ------------------------------------------------------------------

mod units {
    pub trait Metric {
        fn to_metres(&self) -> f64;
    }

    impl Metric for f64 {
        fn to_metres(&self) -> f64 {
            self * 0.3048
        }
    }
}

use units::Metric;

// -----------------------------------------------------------------

use std::fmt;

struct Temperature {
    celsius: f64,
}

// Display is similar to Debug, but Display is for user-facing output, and so
//  cannot be derived.
impl fmt::Display for Temperature {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1}°C", self.celsius)
    }
}

impl Drop for Temperature {
    fn drop(&mut self) {
        println!(" ... dropping Temperature {{ {} }}", self.celsius);
    }
}

// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

// -------------------------------------------------------------------

#[derive(Default)]
struct Stats {
    games: u32,
    wins: u32,
    best_streak: u32,
    favourite_map: Option<String>,
}

// -------------------------------------------------------------------

#[derive(Debug)]
struct WindowOptions {
    title: String,
    width: u32,
    height: u32,
    resizable: bool,
}

impl Default for WindowOptions {
    fn default() -> Self {
        WindowOptions {
            title: String::from("Untitled"),
            width: 800,
            height: 600,
            resizable: true,
        }
    }
}

fn main() {
    // Trait with default method body
    print_tag("Trait with default method body");
    let nut = Hexagon { side: 2.0 };
    println!("{}", nut.summary());

    // Traits as parameters
    print_tag("Traits as parameters");
    let table = Circle { radius: 0.6 };
    let wall = Square { side: 3.0 };
    println!("{:.3} litres", paint_needed(&table, 2));
    println!("{:.3} litres", paint_needed(&wall, 3));

    // Traits and modules
    print_tag("Traits and modules");
    let feet: f64 = 10.0;
    println!("{:.3} m", feet.to_metres());

    // Implementing standard traits
    print_tag("Implementing standard traits");
    let outside = Temperature { celsius: -3.4 };
    println!("It is {outside} outside");
    let label: String = outside.to_string();
    println!("{} characters", label.chars().count());

    // test the Drop trait
    let _outside = Temperature { celsius: 10.0 };

    // Deriving traits
    print_tag("Deriving traits");
    let installed = Version {
        major: 1,
        minor: 9,
        patch: 4,
    };
    let latest = Version {
        major: 1,
        minor: 10,
        patch: 0,
    };

    let copy = installed.clone();
    println!("{}", copy == installed);

    // desugars to PartialOrd::lt(&installed, &latest)
    println!("{}", installed < latest);

    println!("{:?}", installed.clone().max(latest));

    // The Default trait
    print_tag("The Default trait");
    let count: u32 = Default::default();
    let name = String::default();
    let tags: Vec<&str> = Vec::default();
    let nickname: Option<String> = Default::default();
    println!("{count} {name:?} {tags:?} {nickname:?}");

    // #[derive(Default)] builds a value from the defaults of each field
    let fresh = Stats::default();
    println!(
        "{} games, {} wins, best streak {}",
        fresh.games, fresh.wins, fresh.best_streak
    );
    println!("{:?}", fresh.favourite_map);

    // Implement Default yourself
    print_tag("Implement Default yourself");
    let window = WindowOptions::default();
    println!("{window:?}");

    let dialog = WindowOptions {
        title: String::from("Save as"),
        resizable: false,
        ..Default::default()
    };
    println!(
        "{} {}x{} {}",
        dialog.title, dialog.width, dialog.height, dialog.resizable
    );
}
