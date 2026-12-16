use rust_practice::print_tag;
use std::fmt;
use std::fmt::Debug;

struct Countdown {
    remaining: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let current = self.remaining;
        self.remaining -= 1;
        Some(current)
    }
}

// ---------------------------------------------------------------------------

trait Sensor {
    type Reading;

    fn name(&self) -> String;
    fn read(&mut self) -> Self::Reading;
}

struct Thermometer {
    celsius: f64,
}

struct DoorSwitch {
    open: bool,
}

impl Sensor for Thermometer {
    type Reading = f64;

    fn name(&self) -> String {
        String::from("thermometer")
    }

    fn read(&mut self) -> f64 {
        self.celsius += 0.5;
        self.celsius
    }
}

impl Sensor for DoorSwitch {
    type Reading = bool;

    fn name(&self) -> String {
        String::from("front door")
    }

    fn read(&mut self) -> bool {
        self.open = !self.open;
        self.open
    }
}

fn poll<S: Sensor>(sensor: &mut S) -> S::Reading
where
    S::Reading: Debug,
{
    let reading = sensor.read();
    println!("{}: {reading:?}", sensor.name());
    reading
}

// ------------------------------------------------------------------------

fn average(values: impl Iterator<Item = f64>) -> f64 {
    let mut sum = 0.0;
    let mut count = 0;
    for value in values {
        sum += value;
        count += 1;
    }
    sum / count as f64
}

// ----------------------------------------------------------------------

trait Alert: fmt::Display {
    fn level(&self) -> u8;

    fn announce(&self) {
        let marker = "!".repeat(self.level() as usize);
        println!("{marker} {self}");
    }
}

struct DiskFull {
    percent: u8,
}

struct HostDown {
    host: String,
}

impl fmt::Display for DiskFull {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "disk is {}% full", self.percent)
    }
}

impl Alert for DiskFull {
    fn level(&self) -> u8 {
        if self.percent > 95 { 3 } else { 1 }
    }
}

impl fmt::Display for HostDown {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} is not responding", self.host)
    }
}

impl Alert for HostDown {
    fn level(&self) -> u8 {
        2
    }
}

fn worst(alerts: &[&dyn Alert]) -> String {
    let mut worst = alerts[0];
    for alert in alerts {
        if alert.level() > worst.level() {
            worst = *alert;
        }
    }
    worst.to_string()
}

// -----------------------------------------------------------------------
use std::ops::{Add, Neg, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Vec2) -> Vec2 {
        Vec2 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Neg for Vec2 {
    type Output = Vec2;

    fn neg(self) -> Vec2 {
        Vec2 {
            x: -self.x,
            y: -self.y,
        }
    }
}

fn main() {
    // Associated types
    print_tag("Associated types");
    for n in (Countdown { remaining: 3 }) {
        println!("{n}...");
    }
    println!("liftoff");

    let total: u32 = Countdown { remaining: 4 }.sum();
    let all: Vec<u32> = Countdown { remaining: 5 }.collect();
    println!("{total} {all:?}");

    // Your own trait with an associated type
    print_tag("Your own trait with an associated type");
    let mut thermometer = Thermometer { celsius: 20.0 };
    let mut door = DoorSwitch { open: false };

    let temperature = poll(&mut thermometer);
    poll(&mut door);
    poll(&mut door);

    println!("above 20: {}", temperature > 20.0);

    // Constraining an associated type
    print_tag("Constraining an associated type");
    let readings = vec![19.5, 21.0, 22.5];
    println!("{}", average(readings.into_iter()));
    println!("{}", average([1.0, 2.0].into_iter()));

    // Supertraits
    print_tag("Supertraits");
    let disk = DiskFull { percent: 97 };
    let host = HostDown {
        host: String::from("db-2"),
    };

    disk.announce();
    host.announce();
    println!("worst: {}", worst(&[&host, &disk]));

    // Operator overloading
    print_tag("Operator overloading");
    let position = Vec2 { x: 1.0, y: 2.0 };
    let velocity = Vec2 { x: 0.5, y: -1.0 };

    let next = position + velocity;
    println!("{next:?}");
    println!("{:?}", next - position);
    println!("{:?}", -velocity);
    println!("{}", next - velocity == position);

    // Default type parameters
    print_tag("Default type parameters");
    
}
