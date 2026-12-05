# 07 - Functions

How to write reusable pieces of code.

## Key ideas

- Use `fn` to create a function. Names use `snake_case`.
- Each parameter needs a type: `fn greet(name: &str, age: u8)`.
- `-> Type` sets the return type.
- The **last expression without `;`** is returned automatically.
- `return value;` returns early.
- A block `{ ... }` is an expression, so it can give back a value.

## Example

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b   // no semicolon = return this
}

let sum = add(3, 4); // 7
```

## Common mistake

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b;  // ERROR: the `;` turns it into a statement, nothing is returned
}
```

## Run it

```bash
cargo run --bin 07_functions
```

## Try it yourself

- Write `fn square(n: i32) -> i32`.
- Write `fn max(a: i32, b: i32) -> i32`.
