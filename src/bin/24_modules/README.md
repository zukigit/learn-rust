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

When a file gets big, move a module into its own file.
`mod name;` (with a **semicolon**, no `{ }`) tells Rust to load the module
from a file.

This lesson's folder:

```text
24_modules/
├── main.rs              mod greetings;  mod kitchen;
├── greetings.rs         the `greetings` module
├── kitchen.rs           the `kitchen` module, has `pub mod recipes;`
└── kitchen/
    └── recipes.rs       the `kitchen::recipes` module
```

### A module in one file

```rust
// main.rs
mod greetings;

fn main() {
    println!("{}", greetings::hello("Hermione"));
}
```

```rust
// greetings.rs  (no `mod greetings { }` wrapper: the file IS the module)
pub fn hello(name: &str) -> String {
    format!("Hello, {}!", name)
}
```

### A child module in a folder

For `kitchen::recipes`, put the child in a folder with the parent's name:

```rust
// kitchen.rs
pub mod recipes;   // loads kitchen/recipes.rs
```

```rust
// kitchen/recipes.rs
pub fn todays_special() -> String { ... }
```

### Where Rust looks for `mod name;`

| You write | In file | Rust loads |
|-----------|---------|------------|
| `mod greetings;` | `main.rs` | `greetings.rs` (or `greetings/mod.rs`) |
| `pub mod recipes;` | `kitchen.rs` | `kitchen/recipes.rs` (or `kitchen/recipes/mod.rs`) |

`name/mod.rs` is the older style. Both work; `name.rs` + `name/` is preferred today.

### Paths between files: `crate`, `super`, `self`

| Path | Means | Example |
|------|-------|---------|
| `crate::` | the root (`main.rs`) | `crate::greetings::hello("guest")` |
| `super::` | the parent module | in `recipes.rs`: `super::salt()` |
| `self::` | the current module | `self::todays_special()` |

Splitting into files does **not** change visibility: private items stay
private, and a child module can still use its parent's private items.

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
- Add a `farewell` function to `greetings.rs` and call it from `main`.
- Create `kitchen/drinks.rs` with a `pub fn tea()`, add `pub mod drinks;`
  to `kitchen.rs`, and call `kitchen::drinks::tea()` from `main`.
