# 14 - Pattern Matching

How to run different code depending on the shape of a value.

## Key ideas

- `match` compares a value against **patterns**, top to bottom.
- `match` must be **exhaustive**: every possible case must be covered.
- `_` is a catch-all pattern ("anything else").
- `|` means "or": `2 | 3 => ...`
- `4..=9` matches a range.
- Patterns can take data out of enum variants: `Shape::Circle(r) => ...`
- `if let` is a shorter form when you only care about one pattern.

## Example

```rust
match number {
    1 => println!("one"),
    2 | 3 => println!("two or three"),
    4..=9 => println!("4 to 9"),
    _ => println!("other"),
}

if let Shape::Circle(r) = shape {
    println!("radius {}", r);
}
```

## Run it

```bash
cargo run --bin 14_pattern_matching
```

## Try it yourself

- Remove one arm from `value_in_cents` and read the error.
- Add `Shape::Triangle(f64, f64)` (base, height) and handle it in `area`.
