// Modules in OTHER files.
// `mod name;` (with a semicolon) tells Rust: "load this module from a file".
// Rust looks for `greetings.rs` next to this file.
mod greetings;
// `kitchen.rs` next to this file. It has its own child in `kitchen/recipes.rs`.
mod kitchen;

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

    // A public struct with a PRIVATE field.
    // Outside code can read `owner`, but cannot touch `balance` directly.
    // It must go through our methods, so we can check the rules.
    pub struct Account {
        pub owner: String,
        balance: f64, // private
    }

    impl Account {
        // Outside code can't write `Account { owner, balance }` because
        // `balance` is private. So we MUST give it a public constructor.
        pub fn new(owner: &str) -> Account {
            Account { owner: owner.to_string(), balance: 0.0 }
        }

        pub fn deposit(&mut self, amount: f64) {
            if amount > 0.0 {
                self.balance += amount;
            }
        }

        // A "getter": read-only access to a private field.
        pub fn balance(&self) -> f64 {
            self.balance
        }
    }

    // A public enum: ALL its variants are public automatically.
    // (Different from structs, where each field needs its own `pub`.)
    pub enum Status {
        Open,
        Closed,
    }
}

mod config {
    // Constants and statics can be public or private too.
    pub const MAX_ITEMS: usize = 10;
    pub static APP_NAME: &str = "Rust Shop";

    // Private constant: only code inside `config` can use it.
    const DISCOUNT_PERCENT: f64 = 20.0;

    pub fn sale_price(price: f64) -> f64 {
        price * (100.0 - DISCOUNT_PERCENT) / 100.0
    }
}

mod outer {
    pub mod inner {
        // `pub(super)`: visible only to the PARENT module (`outer`).
        pub(super) fn helper() -> &'static str {
            "helper (only outer can call me)"
        }

        // `pub(crate)`: visible anywhere in THIS crate (this program),
        // but not to other crates that use ours as a library.
        pub(crate) fn crate_wide() -> &'static str {
            "crate_wide (anyone in this crate can call me)"
        }
    }

    pub fn call_helper() -> &'static str {
        inner::helper() // OK, `outer` is the parent of `inner`
    }
}

// `use` brings a name into scope so we can write it shorter.
use math::geometry::square_area;
use shop::{Account, Item, Status};
use kitchen::Chef;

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

    // Private field: we can only use the public methods.
    let mut account = Account::new("Harry");
    account.deposit(50.0);
    account.deposit(-10.0); // ignored by our rule in `deposit`
    println!("{} has ${}", account.owner, account.balance());
    // account.balance = 1_000_000.0; // ERROR: field `balance` is private
    // let a = Account { owner: String::from("Ron"), balance: 5.0 }; // ERROR: private field

    // Enum variants are public without writing `pub` on each one.
    for status in [Status::Open, Status::Closed] {
        match status {
            Status::Open => println!("shop is open"),
            Status::Closed => println!("shop is closed"),
        }
    }

    // Public constants and statics.
    println!("{} sells at most {} items", config::APP_NAME, config::MAX_ITEMS);
    println!("sale price of the book = ${}", config::sale_price(item.price));
    // println!("{}", config::DISCOUNT_PERCENT); // ERROR: constant is private

    // pub(crate) and pub(super).
    println!("{}", outer::inner::crate_wide());
    println!("{}", outer::call_helper());
    // outer::inner::helper(); // ERROR: only visible inside `outer`

    // Modules from other files work exactly like inline ones.
    println!("{}", greetings::hello("Hermione"));
    println!("{}", greetings::goodbye("Hermione"));
    // greetings::punctuation(); // ERROR: function `punctuation` is private

    let chef = Chef::new("Ron");
    println!("{}", chef.cook());
    println!("{}", kitchen::recipes::full_menu());
}
