use rust_practice::print_tag;

struct Timer {
    label: String,
    seconds: u32,
}

impl Timer {
    fn describe(&self) -> String {
        format!("{} ({}s left)", self.label, self.seconds)
    }

    fn is_done(&self) -> bool {
        self.seconds == 0
    }

    fn tick(&mut self) {
        if self.seconds > 0 {
            self.seconds -= 1;
        }
    }
}

// ...........................

struct Draft {
    text: String,
}

struct Published {
    text: String,
    url: String,
}

impl Draft {
    fn publish(self, slug: &str) -> Published {
        Published {
            text: self.text,
            url: format!("/posts/{slug}"),
        }
    }
}

#[derive(Debug)]
struct Temperature {
    celsius: f64,
}

impl Temperature {
    fn new(celsius: f64) -> Self {
        Self { celsius }
    }

    fn from_fahrenheit(fahrenheit: f64) -> Self {
        Self::new((fahrenheit - 32.0) / 1.8)
    }

    fn freezing() -> Self {
        Self { celsius: 0.0 }
    }

    fn is_below(&self, other: &Temperature) -> bool {
        self.celsius < other.celsius
    }
}

fn main() {
    let mut tea = Timer {
        label: String::from("tea"),
        seconds: 2,
    };

    print_tag("Methods");
    println!("{}", tea.describe());
    tea.tick();
    tea.tick();
    tea.tick();
    println!("{} done: {}", tea.describe(), tea.is_done());

    // methods that take `self`
    let draft = Draft {
        text: String::from("Hello!"),
    };
    println!("draft.text.as_ptr {:x?}", draft.text.as_ptr());
    let mut post = draft.publish("hello");
    println!("{} at {}", post.text, post.url);
    post.text
        .push_str("sadkajsd lkajsdlk ajsdlk jaslkdjaslkdjaslkdj aslkdjaslkdj");
    println!("post.text.as_ptr {:x?}", post.text.as_ptr());

    // A function in an impl block without a self parameter is an associated
    // function. It belongs to the type rather than to an instance
    print_tag("Associated functions");
    let today = Temperature::new(21.5);
    let oven = Temperature::from_fahrenheit(356.0);
    let ice = Temperature::freezing();

    println!("{today:?} {oven:?}");
    println!("{}", ice.is_below(&today));
}
