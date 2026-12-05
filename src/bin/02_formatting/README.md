# 02 - Formatting

How to put values inside printed text.

## Key ideas

| Syntax      | Meaning                       | Example output |
|-------------|-------------------------------|----------------|
| `{}`        | insert a value                | `31`           |
| `{0}` `{1}` | insert by position            | `Alice`        |
| `{name}`    | insert by name or variable    | `Yangon`       |
| `{:b}`      | binary                        | `11111111`     |
| `{:x}`      | hexadecimal                   | `ff`           |
| `{:>5}`     | right align, width 5          | `    1`        |
| `{:0>5}`    | pad with zeros, width 5       | `00001`        |
| `{:.2}`     | 2 decimal places              | `3.14`         |

## Example

```rust
let city = "Yangon";
println!("I live in {city}");
println!("Pi is about {:.2}", 3.14159);
```

## Run it

```bash
cargo run --bin 02_formatting
```

## Try it yourself

- Print your age in binary.
- Print a price like `$  9.50` using width and decimal places.
