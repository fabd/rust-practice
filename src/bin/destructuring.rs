use rust_practice::print_tag;

fn split_duration(total_seconds: u32) -> (u32, u32) {
    (total_seconds / 60, total_seconds % 60)
}

fn main() {
    print_tag("Swap two variables with tuple trick");
    let mut a = 4;
    let mut b = 10;
    (b, a) = (a, b);

    println!("after the tuple swap trick: ({a}, {b})");

    print_tag("Returning several values with a tuple");
    // assign to a tuple
    let ret: (u32, u32) = split_duration(630);
    println!("(minutes, seconds) = {ret:?}");
    // destructure to separate variables
    let (mins, secs) = split_duration(420);
    println!("(mins, secs) = ({mins}, {secs})");
}
