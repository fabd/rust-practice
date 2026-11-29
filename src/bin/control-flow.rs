use rust_practice::print_tag;

fn main() {
    let battery = 15;

    if battery < 20 {
        println!("Battery low, plug in soon");
    } else {
        println!("Battery fine");
    }

    print_tag("if is an expression");
    let items = 3;
    let label = if items == 1 { "item" } else { "items" };
    println!("{items} {label} in your cart");

    let delivery = if items >= 5 {
        println!("free shipping");
        0.0
    } else {
        4.99
    };
    println!("delivery: {delivery}");

    print_tag("Repeating with loop");
    let mut attempts = 0;

    loop {
        attempts += 1;
        println!("connecting, attempt {attempts}");
        if attempts == 3 {
            break;
        }
    }
    println!("connected");

    print_tag("Loop labels");
    let grid = [[3, 8, 1], [4, 0, 7], [9, 2, 5]];

    'rows: for row in grid {
        for cell in row {
            if cell == 0 {
                println!("found an empty cell, stopping");
                break 'rows;
            }
            println!("cell {cell}");
        }
    }

    // exclusive range, useful with .len()
    print_tag("for and ranges");
    let milkshake_ingr = ["Peanut butter", "Vanilla", "Banana"];
    for i in 0..milkshake_ingr.len() {
        println!(" {}", milkshake_ingr[i]);
    }

    // inclusive range
    for i in (1..=3).rev() {
        print!("{i}... ");
    }
    println!("go!");

    // .step_by()
    for minute in (0..60).step_by(15) {
        println!("10:{minute:02}");
    }

    // .contains()
    let working_hours = 9..17;
    let hour = 18;
    println!("open at {hour}:00? {}", working_hours.contains(&hour));

    let mut n = 1;
    let first_big = loop {
        n *= 3;
        if n > 100 {
            break n;
        }
    };
    println!("{first_big:?}");
}
