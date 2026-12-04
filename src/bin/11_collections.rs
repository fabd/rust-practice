use rust_practice::print_tag;

fn main() {
    let mut scores: Vec<u32> = Vec::new();
    scores.push(40);
    scores.push(75);

    let primes = vec![2, 3, 5, 7];
    let zeros = vec![0.0; 4];

    println!("{scores:?}");
    println!("{primes:?}");
    println!("{zeros:?}");

    // reading elements
    print_tag("Reading elements");
    let planets = vec!["Mercury", "Venus", "Earth", "Mars"];

    let third = planets[2];
    println!("third: {third}");

    match planets.get(10) {
        Some(name) => println!("found {name}"),
        None => println!("there is no planet at index 10"),
    }

    println!("{} planets, first is {:?}", planets.len(), planets.first());
    println!("has Mars? {}", planets.contains(&"Mars"));

    // Changing a Vec
    print_tag("Changing a Vec");
    let mut queue = vec!['b', 'c', 'd'];

    queue.insert(0, 'a');
    println!("after insert: {queue:?}");

    let last = queue.pop();
    println!("popped {last:?}, left {queue:?}");

    let removed = queue.remove(1);
    println!("removed {removed}, left {queue:?}");

    queue.extend(['x', 'y', 'z']);
    println!("after extend: {queue:?}");

    // with filter() instead of retain()
    // let queue2: Vec<char> = queue.iter().copied().filter(|letter| *letter != 'y').collect();
    queue.retain(|letter| *letter != 'y');
    println!("after retain: {queue:?}");

    queue.truncate(2);
    println!("after truncate: {queue:?}");

    queue.clear();
    println!("empty? {}", queue.is_empty());

    // Iterating over a Vec
    print_tag("Iterating over a Vec");
    let mut prices = vec![120, 80, 45];

    // for x in &v borrows the vector and gives you a &T for each element
    let mut total = 0;
    for price in &prices {
        total += price;
    }
    println!("total: {total}");

    // for x in &mut v borrows it mutably and gives you a &mut T; write with *x
    for price in &mut prices {
        *price += 10;
    }
    println!("{prices:?}");

    for (position, price) in prices.iter().enumerate() {
        println!("#{position}: {price}");
    }

    // for x in v consumes the vector
    let names = vec![String::from("tea"), String::from("cake")];
    for name in names {
        println!("{}", name.to_uppercase());
    }

    // A Vec owns its elements
    print_tag("A Vec owns its elements");
    let mut guests = Vec::new();
    let host = String::from("Ada");
    guests.push(host);
    // `host` has moved into `guests`.
 
    let first = &guests[0];
    println!("first guest: {first}");
 
    let copy: String = guests[0].clone();
    guests.push(String::from("Grace"));
    println!("{copy} and {guests:?}");
}
