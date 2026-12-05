# 15 - Option

How Rust handles "maybe there is a value, maybe not".

## Key ideas

- Rust has **no `null`**.
- `Option<T>` is an enum with two variants:
  - `Some(value)` - there is a value
  - `None` - there is no value
- The compiler forces you to handle `None`, so you can't forget it.

```rust
enum Option<T> {
    Some(T),
    None,
}
```

## Ways to get the value out

| Method             | What happens on `None`        |
|--------------------|-------------------------------|
| `match`            | you decide                    |
| `if let Some(x)`   | skip (or use `else`)          |
| `.unwrap_or(v)`    | use default value `v`         |
| `.unwrap()`        | program **crashes** (panic)   |
| `.expect("msg")`   | program crashes with `msg`    |

## Example

```rust
fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 { None } else { Some(a / b) }
}

match divide(10.0, 2.0) {
    Some(x) => println!("result {}", x),
    None => println!("cannot divide by zero"),
}
```

## Run it

```bash
cargo run --bin 15_option
```

## Try it yourself

- Write `fn first_even(nums: &[i32]) -> Option<i32>`.
