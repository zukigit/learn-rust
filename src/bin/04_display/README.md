# 04 - Display

How to choose the way your own type looks when printed with `{}`.

## Key ideas

- `Debug` (`{:?}`) is for programmers. `Display` (`{}`) is for users.
- `Display` **cannot** be derived. You must write it yourself.
- You write it by implementing the `fmt::Display` trait.
- Inside `fmt`, use `write!` to build the text.

## Example

```rust
use std::fmt;

struct Person { name: String, age: u8 }

impl fmt::Display for Person {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} is {} years old", self.name, self.age)
    }
}

// println!("{}", person);  ->  Harry is 20 years old
```

## Run it

```bash
cargo run --bin 04_display
```

## Try it yourself

- Make a `Point { x: i32, y: i32 }` struct that prints as `(3, 4)`.
