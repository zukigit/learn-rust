# 24 - Modules

How to organize code into groups, each in its own file.

## Key ideas

- `mod name;` (with a **semicolon**) loads the module from `name.rs`.
- The file itself is the module, so it has no `mod name { }` wrapper.
- Everything inside a module is **private** by default.
- `pub` makes a function, struct, field or module **public**.
- Use `::` to reach into a module: `kitchen::recipes::menu()`.
- `use` creates a shortcut: `use kitchen::Chef;` then write `Chef::new(...)`.
- Modules can be **nested**: a child of `kitchen` goes in the `kitchen/` folder.

## This lesson's files

```text
24_modules/
├── main.rs              mod kitchen;  mod shop;
├── shop.rs              the `shop` module
├── kitchen.rs           the `kitchen` module, has `pub mod recipes;`
└── kitchen/
    └── recipes.rs       the `kitchen::recipes` module
```

```rust
// main.rs
mod shop;

fn main() {
    let acc = shop::Account::new("Harry");
}
```

```rust
// shop.rs
pub struct Account { ... }
```

## Where Rust looks for `mod name;`

| You write | In file | Rust loads |
|-----------|---------|------------|
| `mod kitchen;` | `main.rs` | `kitchen.rs` (or `kitchen/mod.rs`) |
| `pub mod recipes;` | `kitchen.rs` | `kitchen/recipes.rs` (or `kitchen/recipes/mod.rs`) |

`name/mod.rs` is the older style. Both work; `name.rs` + `name/` is preferred today.

## Paths between files: `crate`, `super`, `self`

| Path | Means | Example |
|------|-------|---------|
| `crate::` | the root (`main.rs`) | `crate::shop::NAME` |
| `super::` | the parent module | in `recipes.rs`: `super::salt()` |
| `self::` | the current module | `self::todays_special()` |

A child module can use its parent's private items (`recipes` can call
`kitchen`'s private `salt()`).

## What can be public or private

| Item | Default | Notes |
|------|---------|-------|
| `fn` | private | `pub fn` to make it public |
| `struct` | private | `pub struct` makes the type public, but **each field** is still private until you add `pub` |
| `enum` | private | `pub enum` makes **all variants** public automatically |
| `const` / `static` | private | `pub const`, `pub static` |
| `mod` | private | `pub mod` to reach it from outside |
| methods in `impl` | private | `pub fn` inside `impl` |

## Private struct fields

A private field can only be changed by the module's own code. That lets you
protect rules, like "a balance can't go up by a negative amount".

```rust
// shop.rs
pub struct Account {
    pub owner: String,
    balance: f64,          // private
}
```

```rust
// main.rs
let acc = shop::Account::new("Harry");
println!("{}", acc.balance());   // OK, a public "getter" method
// acc.balance = 100.0;          // ERROR: private field
```

If a struct has a private field, outside code can't build it with
`Account { ... }`. You must give it a public constructor like `new`.

## More control: `pub(super)` and `pub(crate)`

| Visibility | Who can use it |
|------------|----------------|
| (nothing) | the same module (and its child modules) |
| `pub(super)` | the parent module |
| `pub(crate)` | anywhere in this crate (this program or library) |
| `pub` | everyone, including other crates |

## Run it

```bash
cargo run --bin 24_modules
```

## Try it yourself

- Uncomment `kitchen::salt();` in `main.rs` and read the error.
- Uncomment `account.balance = 1_000_000.0;` and read the error.
- Add a `withdraw` method to `Account` that refuses to go below 0.
- Create `kitchen/drinks.rs` with a `pub fn tea()`, add `pub mod drinks;`
  to `kitchen.rs`, and call `kitchen::drinks::tea()` from `main`.
