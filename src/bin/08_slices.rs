use rust_practice::print_tag;

fn average(values: &[f64]) -> f64 {
    let mut sum = 0.0;
    for v in values {
        sum += v;
    }
    sum / values.len() as f64
}

fn main() {
    let temps = [18, 21, 25, 24, 19, 16, 15];
    let midweek = &temps[2..5];
    println!("{midweek:?}");
    println!("{} days", midweek.len());

    print_tag("Range syntax");
    // let letters = ['a', 'b', 'c', 'd', 'e', 'f'];
    //let x = &letters[2..4];

    print_tag("Slices as parameters");
    let week = [7.5, 8.0, 6.5, 9.0, 7.0];
    let history = vec![6.0, 6.5, 8.5];

    println!("{:.2}", average(&week));
    println!("{:.2}", average(&week[3..]));
    println!("{:.2}", average(&history));

    print_tag("Looking inside a slice");
    let queue = ["ana", "ben", "chloe", "dev"];
    let people = &queue[..];

    println!("{}", people.len());
    println!("{}", people.is_empty());
    println!("{:?} {:?}", people.first(), people.last());
    println!("{:?} {:?}", people.get(2), people.get(10));
    println!("{}", people.contains(&"ben"));
    println!("{}", people.starts_with(&["ana", "ben"]));

    let (front, back) = people.split_at(1);
    println!("{front:?} {back:?}");

    print_tag("Mutable slices");
    let mut volumes = [40, 95, 120, 70, 101];
    cap_at(&mut volumes[1..], 100);
    println!("{volumes:?}");

    // thin vs fat pointer, &array > length is known at compile time
    let small_array = [1, 2, 3, 4];
    let sa_slice1 = &small_array; // array reference, thin pointer (8 bytes)
    let sa_slice2 = &small_array[0..1]; // fat pointer (16 bytes)
    println!("sa_slice.len() {}", sa_slice1.len());
    println!(
        "sa_slice1.as_ptr {:x?} sa_slice2.as_ptr {:x?}",
        sa_slice1.as_ptr(),
        sa_slice2.as_ptr()
    );

    // slice methods
    let mut nums = [7, 3, 9, 2, 11];
    nums.sort();
    println!(" nums.sort {nums:?}");

    print_tag("two mutable parts at once");
    let mut scores = [10, 20, 30, 40];
    let (left, right) = scores.split_at_mut(2);
    left[0] += right[1];
    right[0] = 0;
    println!("{scores:?}");

    print_tag("String slices");
    let log_line = String::from("2026-09-26 ERROR disk full");
    let date = &log_line[..10];
    let level = &log_line[11..16];
    let message = &log_line[17..];
    println!("[{date}] [{level}] [{message}]");

    let sentence = "  slices✂️ borrow without copying ";
    let trimmed = sentence.trim();
    println!("[{trimmed}]");
    for word in trimmed.split(' ') {
        println!("{word} ({} bytes)", word.len());
    }
    println!("{}", trimmed.starts_with("slices"));
}

fn cap_at(values: &mut [u32], limit: u32) {
    for v in values {
        if *v > limit {
            *v = limit;
        }
    }
}
