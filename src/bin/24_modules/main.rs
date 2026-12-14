// `mod name;` (with a semicolon) loads a module from another file.
mod kitchen; // kitchen.rs, and its child kitchen/recipes.rs
mod shop; // shop.rs

// `use` brings a name into scope so we can write it shorter.
use kitchen::Chef;
use shop::{Account, Status};

fn main() {
    // Full path with `::`.
    println!("{}", kitchen::recipes::menu());

    // Short name thanks to `use`.
    let chef = Chef::new("Ron");
    println!("{}", chef.cook());
    // kitchen::salt(); // ERROR: function `salt` is private
    // kitchen::recipes::prep(); // ERROR: `prep` is only visible inside `kitchen`

    // Private field: we can only use the public methods.
    let mut account = Account::new("Harry");
    account.deposit(50.0);
    account.deposit(-10.0); // ignored by our rule in `deposit`
    println!("{} has ${}", account.owner, account.balance());
    // account.balance = 1_000_000.0; // ERROR: field `balance` is private

    // Enum variants are public without writing `pub` on each one.
    for status in [Status::Open, Status::Closed] {
        match status {
            Status::Open => println!("shop is open"),
            Status::Closed => println!("shop is closed"),
        }
    }
}
