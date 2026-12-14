// This file is the `shop` module. Everything is PRIVATE unless marked `pub`.

pub const NAME: &str = "Rust Shop";

// A public struct with a PRIVATE field.
// Outside code can read `owner`, but cannot touch `balance` directly.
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
pub enum Status {
    Open,
    Closed,
}
