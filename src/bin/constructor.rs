// in a module, fields are private unless marked pub, so code outside the module
// can't write Temperature { celsius: 21.5 } at all and has to go through the
// functions you make public.

mod shop {
    pub struct Order {
        pub id: u32,
        total_cents: u64,
    }

    impl Order {
        pub fn new(id: u32) -> Self {
            Self { id, total_cents: 0 }
        }

        pub fn add(&mut self, cents: u64) {
            self.total_cents += cents;
        }

        pub fn total(&self) -> u64 {
            self.total_cents
        }
    }
}

struct Units;

impl Units {
    fn km_to_miles(km: f64) -> f64 {
        km * 0.621371
    }
}

fn main() {
    let mut order = shop::Order::new(7);
    order.add(1250);
    order.add(399);
    println!("order {} costs {} cents", order.id, order.total());

    // Unit structs can have associated functions
    println!("{:.1}", Units::km_to_miles(42.195));
}
