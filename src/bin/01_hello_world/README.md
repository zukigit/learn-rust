# 01 - Hello World

Your first Rust program.

## Key ideas

- Every program starts in the `main` function.
- `println!` prints text and a new line.
- `print!` prints text without a new line.
- The `!` means it is a **macro** (a piece of code that writes code for you).
- Every statement ends with a semicolon `;`.
- `//` starts a comment. Rust ignores comments.

## Example

```rust
fn main() {
    println!("Hello, world!");
}
```

## Run it

```bash
cargo run --bin 01_hello_world
```

## Try it yourself

- Print your own name.
- Print two lines using `print!` and `\n`.
