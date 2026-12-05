# 22 - Closures

Small, unnamed functions you can store in a variable.

## Key ideas

- Syntax: `|parameters| expression`
- Types are usually optional: `|x| x * 2`
- Use `{ }` for multiple lines: `|x| { ...; result }`
- Closures can **capture** (use) variables from their surroundings.
- If a closure changes a captured variable, the closure must be `mut`.
- `move` makes the closure take **ownership** of captured variables.
- Pass a closure to a function with `impl Fn(i32) -> i32`.

## Function vs Closure

```rust
fn add_fn(a: i32, b: i32) -> i32 { a + b }  // function
let add_cl = |a, b| a + b;                  // closure
```

## Example

```rust
let bonus = 10;
let add_bonus = |score| score + bonus;  // uses `bonus` from outside
println!("{}", add_bonus(50));          // 60
```

## Run it

```bash
cargo run --bin 22_closures
```

## Try it yourself

- Make a closure `is_even` that returns `true` for even numbers.
- Write `fn apply(f: impl Fn(i32) -> i32, v: i32) -> i32`.
