use rust_practice::print_tag;

struct Account {
    owner: String,
    balance: i64,
    active: bool,
}

struct Reading {
    sensor: String,
    celsius: f64,
}

fn reading_from(sensor: &str, celsius: f64) -> Reading {
    Reading {
        sensor: sensor.to_string(),
        celsius,
    }
}

struct Settings {
    volume: u8,
    brightness: u8,
    dark_mode: bool,
}

#[derive(Debug)]
struct Rgb(u8, u8, u8);

struct Meters(f64);
struct Seconds(f64);

fn speed(distance: Meters, time: Seconds) -> f64 {
    distance.0 / time.0
}

struct Maintenance;

#[derive(Debug)]
struct Ticket {
    id: u32,
    title: String,
    tags: Vec<String>,
}

#[derive(Debug)]
struct Version(u8, u8, u8);

fn main() {
    let mut account = Account {
        owner: String::from("ferris"),
        balance: 250,
        active: true,
    };

    println!("{} has {}", account.owner, account.balance);
    println!("active: {}", account.active);

    print_tag("Changing fields");
    account.balance -= 40;
    account.owner.push_str("_the_crab");
    println!("{} has {}", account.owner, account.balance);

    // field init shorthand
    print_tag("Field init shorthand");
    let r = reading_from("attic", 31.5);
    println!("{}: {}", r.sensor, r.celsius);

    // destructuring
    let Reading { sensor, .. } = r;
    println!("sensor {:?}", sensor);

    // struct update syntax
    print_tag("Struct update syntax");
    let defaults = Settings {
        volume: 50,
        brightness: 80,
        dark_mode: false,
    };
    let night = Settings {
        brightness: 20,
        dark_mode: true,
        ..defaults
    };

    println!("{} {} {}", night.volume, night.brightness, night.dark_mode);
    println!("{} {}", defaults.brightness, defaults.dark_mode);

    // tuple
    let red: (u8, u8, u8) = (255, 0, 0);
    println!("red.0 {}", red.0);

    print_tag("Tuple struct");
    // assignment
    let coral = Rgb(255, 127, 80);
    println!("coral = {coral:?}");
    println!("red {} green {} blue {}", coral.0, coral.1, coral.2);

    // destructuring
    let Rgb(r, g, b) = coral;
    println!("#{r:02x}{g:02x}{b:02x}");

    // tuple struct > newtype
    let d = Meters(100.0);
    let t = Seconds(9.58);
    println!("{:.2} m/s", speed(d, t));

    print_tag("Unit struct");
    let _mode = Maintenance;
    println!("{} bytes", std::mem::size_of::<Maintenance>());

    print_tag("Printing structs with #[derive(Debug)]");
    let ticket = Ticket {
        id: 42,
        title: String::from("Fix login"),
        tags: vec![String::from("bug"), String::from("auth")],
    };
    let version = Version(1, 4, 0);

    println!("{ticket:?}");
    println!("{version:?}");
    println!("{ticket:#?}");

    println!("#{} {}", ticket.id, ticket.title);
    println!("{} tags", ticket.tags.len());
    println!("v{}.{}.{}", version.0, version.1, version.2);
}
