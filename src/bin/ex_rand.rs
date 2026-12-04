use rand::prelude::*;

fn main() {
    let mut rng = rand::rng();

    // An integer in an inclusive range.
    let die = rng.random_range(1..=6);
    println!("die roll        = {die}");

    // A float in 0.0..1.0, and a weighted coin flip.
    let unit: f64 = rng.random();
    println!("unit float      = {unit:.4}");
    println!("70% heads?      = {}", rng.random_bool(0.7));

    // Pick one item out of a slice, and shuffle a whole one.
    let crabs = ["Ferris", "Corro", "Rustacean"];
    println!("random crab     = {}", crabs.choose(&mut rng).unwrap());

    let mut deck: Vec<u32> = (1..=10).collect();
    deck.shuffle(&mut rng);
    println!("shuffled 1..=10 = {deck:?}");
}
