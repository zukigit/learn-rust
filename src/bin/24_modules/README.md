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
