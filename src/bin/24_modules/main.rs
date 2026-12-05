// A module groups related code together.
mod math {
    // Items are PRIVATE by default. `pub` makes them public.
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn multiply(a: i32, b: i32) -> i32 {
        a * b
    }

    // Private: only code inside `math` can use this.
    fn secret() -> i32 {
        42
    }

    pub fn reveal() -> i32 {
        secret() // OK, we are inside `math`
    }

    // Modules can be nested.
    pub mod geometry {
        pub fn square_area(side: f64) -> f64 {
            side * side
        }
    }
}

mod shop {
    // A public struct. Each field also needs `pub` to be public.
    pub struct Item {
        pub name: String,
        pub price: f64,
    }

    impl Item {
        pub fn new(name: &str, price: f64) -> Item {
            Item { name: name.to_string(), price }
        }
    }
}

// `use` brings a name into scope so we can write it shorter.
use math::geometry::square_area;
use shop::Item;

fn main() {
    // Full path with `::`.
    println!("add      = {}", math::add(2, 3));
    println!("multiply = {}", math::multiply(4, 5));
    println!("reveal   = {}", math::reveal());
    // math::secret(); // ERROR: function `secret` is private

    // Short name thanks to `use`.
    println!("area     = {}", square_area(3.0));

    let item = Item::new("Book", 12.5);
    println!("{} costs ${}", item.name, item.price);
}
