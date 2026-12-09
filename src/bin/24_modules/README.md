# 24 - Modules

How to organize code into groups.

## Key ideas

- `mod name { ... }` creates a module.
- Everything inside a module is **private** by default.
- `pub` makes a function, struct, field or module **public**.
- Use `::` to reach into a module: `math::add(2, 3)`.
- `use` creates a shortcut: `use math::add;` then call `add(2, 3)`.
- Modules can be **nested**: `math::geometry::square_area`.
- For a `pub struct`, each field also needs `pub` to be public.

## What can be public or private

| Item | Default | Notes |
|------|---------|-------|
| `fn` | private | `pub fn` to make it public |
| `struct` | private | `pub struct` makes the type public, but **each field** is still private until you add `pub` |
| `enum` | private | `pub enum` makes **all variants** public automatically |
| `const` / `static` | private | `pub const`, `pub static` |
| `mod` | private | `pub mod` to reach it from outside |
| methods in `impl` | private | `pub fn` inside `impl` |
| local variables (`let`) | - | never public or private, they only exist inside their block |

## Private struct fields

A private field can only be changed by the module's own code. That lets you
protect rules, like "a balance can't go up by a negative amount".

```rust
mod shop {
    pub struct Account {
        pub owner: String,
        balance: f64,          // private
    }

    impl Account {
        pub fn new(owner: &str) -> Account {
            Account { owner: owner.to_string(), balance: 0.0 }
        }
        pub fn balance(&self) -> f64 {   // a "getter"
            self.balance
        }
    }
}

let acc = shop::Account::new("Harry");
println!("{}", acc.balance());   // OK
// acc.balance = 100.0;          // ERROR: private field
```

If a struct has a private field, outside code can't build it with
`Account { ... }`. You must give it a public constructor like `new`.

## More control: `pub(crate)` and `pub(super)`

| Visibility | Who can use it |
|------------|----------------|
| (nothing) | the same module (and its child modules) |
| `pub(super)` | the parent module |
| `pub(crate)` | anywhere in this crate (this program or library) |
| `pub` | everyone, including other crates |

## Example

```rust
mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }
    fn secret() -> i32 { 42 }   // private
}

use math::add;

fn main() {
    println!("{}", add(1, 2));
    // math::secret();  // ERROR: private
}
```

## Modules in other files

In a bigger project, `mod math;` (with a semicolon) tells Rust to load the
module from a file named `math.rs`. This lesson keeps everything in one file
to stay simple.

## Run it

```bash
cargo run --bin 24_modules
```

## Try it yourself

- Add a `pub fn subtract` to `math`.
- Try to call `math::secret()` and read the error.
- Uncomment `account.balance = 1_000_000.0;` and read the error.
- Add a `withdraw` method to `Account` that refuses to go below 0.
- Remove `pub` from `pub(super) fn helper` and see who can still call it.
