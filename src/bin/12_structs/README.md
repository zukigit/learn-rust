# 12 - Structs

How to make your own data types by grouping values.

## Key ideas

- `struct` groups named fields together.
- Create one with `Name { field: value, ... }`.
- Read a field with a dot: `rect.width`.
- `impl Name { ... }` adds functions to the struct.
  - **Method**: first parameter is `&self` (or `&mut self`). Call: `rect.area()`.
  - **Associated function**: no `self`. Call: `Rectangle::new(10, 20)`.
- **Tuple struct**: `struct Color(u8, u8, u8);` fields are `.0`, `.1`, `.2`.

## Example

```rust
struct Rectangle { width: u32, height: u32 }

impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }   // shorthand for width: width
    }
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

let r = Rectangle::new(3, 4);
println!("{}", r.area()); // 12
```

## Run it

```bash
cargo run --bin 12_structs
```

## Try it yourself

- Add a method `fn is_square(&self) -> bool`.
- Make a `Student` struct with `name` and `grade`.
