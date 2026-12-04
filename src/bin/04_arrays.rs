use rust_practice::print_tag;

fn describe(values: &[i32]) {
    println!("{} values, first is {:?}", values.len(), values.first());
}
fn main() {
    let weekdays = ["Mon", "Tue", "Wed", "Thu", "Fri"];
    let readings: [f64; 4] = [20.5, 21.0, 19.8, 22.3];
    let zeros = [0u8; 6];
    println!("{weekdays:?}");
    println!("{readings:?}");
    println!("{zeros:?}");

    print_tag("Array indexing");
    let mut board = ['.'; 9];
    board[4] = 'X';
    board[0] = 'O';
    println!("first: {}, centre: {}", board[0], board[4]);
    println!("cells: {}", board.len());
    println!("{:?}", board.first());
    println!("{}", board.contains(&'X'));

    print_tag("Arrays can hold arrays");
    let grid = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    println!("{}", grid[1][2]);
    println!("{:?}", grid[2]);

    print_tag("Looping over an array");
    let temperatures = [18, 23, 31, 27, 16];
    let mut hot_days = 0;
    for t in temperatures {
        if t > 25 {
            hot_days += 1;
        }
    }
    println!("{hot_days} hot days out of {}", temperatures.len());

    print_tag("Passing arrays to functions");
    let small = [7, 8];
    let large = [1, 2, 3, 4, 5, 6];
    describe(&small);
    describe(&large);
    describe(&large[2..4]);
}
