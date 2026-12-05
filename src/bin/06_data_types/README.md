# 06 - Data Types

The basic kinds of values in Rust.

## Scalar types (one value)

| Type             | Example       | Notes                                   |
|------------------|---------------|-----------------------------------------|
| `i8` … `i128`    | `-42`         | signed integers (can be negative)       |
| `u8` … `u128`    | `255`         | unsigned integers (0 or more)           |
| `i32`            | `5`           | default integer type                    |
| `f64`            | `9.99`        | default float type (`f32` also exists)  |
| `bool`           | `true`        | `true` or `false`                       |
| `char`           | `'R'`, `'🦀'` | one character, single quotes            |

## Compound types (many values)

| Type    | Example                 | Notes                          |
|---------|-------------------------|--------------------------------|
| Tuple   | `("Harry", 20)`         | fixed size, types can be mixed |
| Array   | `[10, 20, 30]`          | fixed size, all the same type  |

## Key ideas

- Rust usually **guesses** the type, but you can write it: `let x: u8 = 5;`
- `"42".parse()` turns text into a number.
- `as` converts one number type to another: `5 as f64`.
- Get tuple items with `.0`, `.1`. Get array items with `[0]`, `[1]`.

## Run it

```bash
cargo run --bin 06_data_types
```

## Try it yourself

- Set a `u8` to `256` and read the error.
- Make a tuple with your name, age and height.
