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

## Crates you will meet: `thiserror` and `anyhow`

Writing `Display` and `From` by hand gets boring. Real projects use two crates.
`with_crates.rs` shows the same lesson written with them.

| | `thiserror` | `anyhow` |
|---|---|---|
| What it does | writes the code for your error enum | one "any error" type |
| Replaces | hand-written `Display`, `Error`, `From` | `Box<dyn Error>` |
| Caller can `match` on the kind | yes | no, only `Ok` / `Err` |
| Use it in | libraries, code whose callers react to errors | apps: `main`, CLI tools, servers |

### `thiserror`

```rust
use thiserror::Error;

#[derive(Debug, Error)]           // writes `impl Error`
enum ToolError {
    #[error("unknown tool '{0}'")] // writes the Display message
    UnknownTool(String),

    #[error("bad number")]
    BadNumber(#[from] ParseIntError), // writes `impl From<ParseIntError>`
}
```

`#[from]` also marks the inner error as the **source** (the cause), so don't
repeat it in the message with `{0}`, or it gets printed twice.

### `anyhow`

```rust
use anyhow::{bail, Context};

fn parse_port(text: &str) -> anyhow::Result<u16> {  // Result<u16, anyhow::Error>
    let port: u16 = text
        .parse()
        .with_context(|| format!("'{}' is not a valid port", text))?;
    if port == 0 {
        bail!("port can't be 0");   // return an error right away
    }
    Ok(port)
}
```

- `.context("...")` adds a message and keeps the original error underneath.
- `.with_context(|| ...)` is the same, but only builds the message on error.
- `bail!("...")` is short for `return Err(anyhow!("..."))`.
- It is still a normal `Result`: `is_err()`, `if let Err(e)`, `match Ok/Err`
  and `unwrap_or` all work.

### Printing an `anyhow` error

| Format | Prints |
|--------|--------|
| `{}` | only the top message: `calling mul` |
| `{:#}` | the whole chain on one line: `calling mul: bad number: invalid digit found in string` |
| `{:?}` | a multi-line `Caused by:` report (what `main` prints when it returns `Err`) |

### Using both together

A common pattern: modules define `thiserror` enums, and `main` uses `anyhow`
to just report whatever went wrong, with `.context()`. This works because
`?` turns any `Error` into an `anyhow::Error`.

To add them to a project: `cargo add thiserror anyhow`.

## Run it

```bash
cargo run --bin 27_custom_errors
```

## Try it yourself

- Add a `"div"` tool and a `DivideByZero` error variant.
- Change `main` to return `Result<(), Box<dyn Error>>` and use `?` inside it.
- In `with_crates.rs`, add a `DivideByZero` variant with `#[error("...")]`
  and compare how much code it takes versus `main.rs`.
- Change `main` to return `anyhow::Result<()>`, return an error, and read
  the `Caused by:` report.
