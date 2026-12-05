# 16 - Error Handling

How to deal with things that can go wrong.

## Key ideas

- `Result<T, E>` is an enum for operations that can fail:
  - `Ok(value)` - success
  - `Err(error)` - failure
- Use `match` to handle both cases.
- The **`?` operator** passes an error up to the caller:
  - If `Ok(v)`, it gives you `v` and continues.
  - If `Err(e)`, it returns `Err(e)` from the function right away.
- `?` only works inside a function that returns `Result` (or `Option`).
- `panic!` crashes the program. Use it only for real bugs.

## Example

```rust
fn parse_age(text: &str) -> Result<u8, String> {
    match text.parse::<u8>() {
        Ok(age) => Ok(age),
        Err(_) => Err(String::from("not a number")),
    }
}

fn double_age(text: &str) -> Result<u8, String> {
    let age = parse_age(text)?;  // returns early on error
    Ok(age * 2)
}
```

## Option vs Result

| Type        | Use when...                         |
|-------------|-------------------------------------|
| `Option<T>` | the value might be missing          |
| `Result<T,E>` | the operation might fail, and you want to say **why** |

## Run it

```bash
cargo run --bin 16_error_handling
```

## Try it yourself

- Write `fn safe_divide(a: i32, b: i32) -> Result<i32, String>`.
