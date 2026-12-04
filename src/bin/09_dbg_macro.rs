// The dbg! macro

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let mut score: u32 = 10_000;
    dbg!(score);
    score = 10;
    println!("score = {score}");

    let mut pt1 = Point { x: 10, y: -5 };
    dbg!(&pt1);

    pt1.x = 200;
    println!("pt1 = {{ {}, {} }}", pt1.x, pt1.y);
}
