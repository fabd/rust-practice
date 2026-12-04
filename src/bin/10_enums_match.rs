use rust_practice::print_tag;

// ....................................................

#[derive(Debug)]
enum Direction {
    North,
    East,
    South,
    West,
}

fn arrow(direction: Direction) -> char {
    match direction {
        Direction::North => '↑',
        Direction::East => '→',
        Direction::South => '↓',
        Direction::West => '←',
    }
}

// ....................................................

enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

fn plan(day: Weekday) -> &'static str {
    match day {
        Weekday::Sat | Weekday::Sun => "rest",
        Weekday::Fri => {
            println!("(payday)");
            "work, then pizza"
        }
        _ => "work",
    }
}

// ....................................................

#[derive(Debug)]
enum Payment {
    Cash,
    Card { last4: u16, contactless: bool },
    Transfer(String),
}

fn receipt_line(payment: &Payment) -> String {
    match payment {
        Payment::Cash => String::from("paid in cash"),
        Payment::Card { last4, contactless } => {
            let how = if *contactless { "tap" } else { "chip" };
            format!("card ending {last4} ({how})")
        }
        Payment::Transfer(iban) => format!("transfer from {iban}"),
    }
}

// ....................................................

enum Job {
    Queued,
    Running { progress: u8 },
    Failed(String),
    Done,
}

impl Job {
    fn is_finished(&self) -> bool {
        match self {
            Job::Done | Job::Failed(_) => true,
            Job::Queued | Job::Running { .. } => false,
        }
    }

    fn status(&self) -> String {
        match self {
            Job::Queued => String::from("waiting"),
            Job::Running { progress } => format!("{progress}%"),
            Job::Failed(reason) => format!("error: {reason}"),
            Job::Done => String::from("done"),
        }
    }

    fn advance(&mut self) {
        *self = match self {
            Job::Queued => Job::Running { progress: 0 },
            Job::Running { progress } if *progress >= 50 => Job::Done,
            Job::Running { progress } => Job::Running {
                progress: *progress + 50,
            },
            Job::Done => Job::Done,
            _ => Job::Done,
        };
    }
}

// ....................................................

enum Jobz {
    Running { progress: u8 },
    Done,
}

fn remaining(job: &Jobz) -> u8 {
    let Jobz::Running { progress } = job else {
        return 0;
    };
    100 - progress
}

// ....................................................

#[derive(Debug, PartialEq)]
enum Seat {
    Aisle(u8),
    Window(u8),
    Standby,
}

enum Upload {
    Pending,
    Ready(String),
}

fn main() {
    let heading = Direction::East;
    println!("heading {heading:?}");

    let route = [Direction::North, Direction::West, Direction::South];
    println!("{route:?}");

    // match
    print_tag("match");
    let route = [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ];
    for direction in route {
        print!("{}", arrow(direction));
    }
    println!();

    // Several patterns, blocks and the catch-all
    print_tag("Several patterns, blocks and the catch-all");
    let week = [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ];
    for day in week {
        println!("{}", plan(day));
    }

    // Variants that carry data
    print_tag("Variants that carry data");
    let payments = [
        Payment::Cash,
        Payment::Card {
            last4: 1881,
            contactless: false,
        },
        Payment::Transfer(String::from("NL91 ABNA")),
    ];
    for payment in &payments {
        println!("{payment:?}");
        println!("  {}", receipt_line(payment));
    }

    // Methods on enums
    print_tag("Methods on enums");
    let mut job = Job::Queued;
    while !job.is_finished() {
        println!("{}", job.status());
        job.advance();
    }
    println!("{}", job.status());

    let broken = Job::Failed(String::from("disk full"));
    println!("{} {}", broken.status(), broken.is_finished());

    // if let: matching a single pattern
    print_tag("if let: matching a single pattern");
    let jobs = [
        Job::Running { progress: 30 },
        Job::Failed(String::from("timeout")),
        Job::Queued,
    ];

    // if let PATTERN = VALUE reads as "if VALUE matches PATTERN"
    for job in &jobs {
        // match job {
        //     Job::Failed(reason) => {
        //         println!("retrying after: {reason}");
        //     }
        //     Job::Running { progress } => {
        //         println!("still running at {progress}%");
        //     }
        //     _ => {
        //         println!("nothing to do");
        //     }
        // }

        if let Job::Failed(reason) = job {
            println!("retrying after: {reason}");
        } else if let Job::Running { progress } = job {
            println!("still running at {progress}%");
        } else {
            println!("nothing to do");
        }
    }

    // let else
    print_tag("let else");
    println!("{}", remaining(&Jobz::Running { progress: 70 }));
    println!("{}", remaining(&Jobz::Done));

    // Comparing enums with PartialEq
    print_tag("Comparing enums with PartialEq");
    let mine = Seat::Window(12);
    let yours = Seat::Window(12);
    let theirs = Seat::Aisle(12);

    println!("{}", mine == yours);
    println!("{}", mine == theirs);
    println!("{}", Seat::Standby != mine);
    assert_eq!(mine, Seat::Window(12));

    // Moving data out with if let
    print_tag("Moving data out with if let");
    let upload = Upload::Ready(String::from("photo.png"));
    if let Upload::Ready(ref path) = upload {
        println!("sending {path}");
    }
    if let Upload::Pending = &upload {
        println!("still pending");
    }
}
