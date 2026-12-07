# 27 - Custom Errors

How to make your own error types, the way real Rust programs do.

## Key ideas

- Use an **enum** for errors, one variant per kind of failure.
- Implement `fmt::Display` for the message, and `std::error::Error` to make it
  a proper error type.
- Implement `From<OtherError> for MyError` so `?` converts errors for you.
- `Box<dyn Error>` means "any error". Good for `main` and quick code.
- `option.ok_or(err)?` turns a missing `Option` value into an error.

## Example

```rust
#[derive(Debug)]
enum ToolError {
    UnknownTool(String),
    BadNumber(ParseIntError),
}

impl From<ParseIntError> for ToolError {
    fn from(e: ParseIntError) -> Self { ToolError::BadNumber(e) }
}

fn parse(text: &str) -> Result<i64, ToolError> {
    let n: i64 = text.parse()?;   // converted automatically
    Ok(n)
}
```

## Crates you will meet

Writing `Display` and `From` by hand gets boring. Real projects use:

- [`thiserror`](https://docs.rs/thiserror) - derive custom error enums (libraries).
- [`anyhow`](https://docs.rs/anyhow) - a better `Box<dyn Error>` (applications).

This lesson does it by hand so you know what those crates generate.

## Run it

```bash
cargo run --bin 27_custom_errors
```

## Try it yourself

- Add a `"div"` tool and a `DivideByZero` error variant.
- Change `main` to return `Result<(), Box<dyn Error>>` and use `?` inside it.
