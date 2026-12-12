use rust_practice::print_tag;
use std::fmt::Display;

trait Discount {
    fn apply(&self, cents: u32) -> u32;
    fn label(&self) -> String;
}

struct PercentOff(u32);
struct AmountOff(u32);
struct FreeShipping;
struct NoDiscount;

impl Discount for PercentOff {
    fn apply(&self, cents: u32) -> u32 {
        cents - cents * self.0 / 100
    }

    fn label(&self) -> String {
        format!("{}% off", self.0)
    }
}

impl Discount for AmountOff {
    fn apply(&self, cents: u32) -> u32 {
        cents.saturating_sub(self.0)
    }

    fn label(&self) -> String {
        format!("{} cents off", self.0)
    }
}

impl Discount for FreeShipping {
    fn apply(&self, cents: u32) -> u32 {
        cents.saturating_sub(499)
    }

    fn label(&self) -> String {
        String::from("free shipping")
    }
}

impl Discount for NoDiscount {
    fn apply(&self, cents: u32) -> u32 {
        cents
    }

    fn label(&self) -> String {
        String::from("no discount")
    }
}

fn checkout(cents: u32, discount: &dyn Discount) -> u32 {
    discount.apply(cents)
}

fn parse_code(code: &str) -> Option<Box<dyn Discount>> {
    if let Some(percent) = code.strip_prefix("PCT") {
        let percent: u32 = percent.parse().ok()?;
        Some(Box::new(PercentOff(percent)))
    } else if let Some(cents) = code.strip_prefix("CUT") {
        let cents: u32 = cents.parse().ok()?;
        Some(Box::new(AmountOff(cents)))
    } else {
        None
    }
}

struct Customer {
    name: String,
    discount: Box<dyn Discount>,
}

impl Customer {
    fn pay(&self, cents: u32) -> u32 {
        self.discount.apply(cents)
    }
}

fn main() {
    // The problem: one list, many types
    print_tag("The problem: one list, many types");
    let spring_sale = PercentOff(20);
    let coupon = AmountOff(500);
    println!("{}", spring_sale.apply(4000));
    println!("{}", coupon.apply(4000));

    // dyn Trait behind a pointer
    print_tag("dyn Trait behind a pointer");
    println!("{}", checkout(2500, &PercentOff(10)));
    println!("{}", checkout(2500, &AmountOff(300)));

    let pick: &dyn Discount = if 2500 > 2000 {
        &PercentOff(10)
    } else {
        &AmountOff(300)
    };
    println!("{}", checkout(2500, pick));

    // Box<dyn Trait>: owned trait objects
    print_tag("Box<dyn Trait>: owned trait objects");
    let discounts: Vec<Box<dyn Discount>> = vec![
        Box::new(PercentOff(15)),
        Box::new(FreeShipping),
        Box::new(AmountOff(1000)),
    ];
    println!("sizeof dyn discount = {}", size_of::<Box<dyn Discount>>());

    let mut price = 10_499;
    for discount in &discounts {
        price = discount.apply(price);
        println!("{:<14} -> {price}", discount.label());
    }

    // Returning trait objects
    print_tag("Returning trait objects");
    for code in ["PCT50", "CUT750", "HELLO", "PCTxyz"] {
        match parse_code(code) {
            Some(discount) => println!("{code}: {}", discount.apply(3000)),
            None => println!("{code}: not a valid code"),
        }
    }

    // Trait objects in struct fields
    print_tag("Trait objects in struct fields");
    let customers = [
        Customer {
            name: String::from("Ana"),
            discount: Box::new(PercentOff(10)),
        },
        Customer {
            name: String::from("Ben"),
            discount: Box::new(NoDiscount),
        },
    ];

    for customer in &customers {
        println!("{} pays {}", customer.name, customer.pay(1200));
    }

    // Static and dynamic dispatch
    print_tag("Static and dynamic dispatch");
    println!("&u32:             {}", size_of::<&u32>());
    println!("Box<u32>:         {}", size_of::<Box<u32>>());
    println!("&dyn Display:     {}", size_of::<&dyn Display>());
    println!("Box<dyn Display>: {}", size_of::<Box<dyn Display>>());
}
