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
}
