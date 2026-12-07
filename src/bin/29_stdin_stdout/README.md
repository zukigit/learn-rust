# 29 - Stdin and Stdout

How to read input line by line and write replies. This is a tiny
"request -> response" loop.

## Key ideas

- `io::stdin().lock().lines()` reads one line at a time until **EOF**.
- Each line is an `io::Result<String>`, so use `?` (or `unwrap`).
- `println!` / `writeln!(stdout, ...)` write to **stdout**.
- `eprintln!` writes to **stderr**: use it for logs and debug messages.
- stdout is buffered. Call `stdout.flush()` so the other side gets the reply now.
- `main` can return `io::Result<()>` so `?` works inside it.

## Example

```rust
use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    let mut out = io::stdout();
    for line in io::stdin().lock().lines() {
        let line = line?;
        writeln!(out, "you said: {}", line)?;
        out.flush()?;
    }
    Ok(())
}
```

## Run it

```bash
cargo run --bin 29_stdin_stdout
```

Type `echo hi`, `upper rust`, `add 1 2 3`, then `quit`.

You can also pipe input in. Logs go to stderr, so you can hide them:

```bash
printf 'add 1 2\nupper hello\n' | cargo run -q --bin 29_stdin_stdout 2>/dev/null
```

## Try it yourself

- Add a `reverse` command.
- Run the pipe example without `2>/dev/null` and see logs and output mixed.
