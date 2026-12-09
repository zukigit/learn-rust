# 33 - Macros

Code that writes code.

## Key ideas

- A macro call has a `!`: `println!`, `vec!`, `my_macro!`.
- Macros run at **compile time** and expand into normal Rust code.
- A macro can do things a function can't:
  - take **any number** of arguments (`println!("{} {}", a, b)`)
  - accept **custom syntax** (`hashmap! { "a" => 1 }`)
  - generate **new items** like functions and structs
  - check things at compile time (`println!` checks the format string)
- Rule of thumb: use a **function** when you can, a **macro** when you must.

## `macro_rules!`

Each rule is `(pattern) => { code }`. The first matching rule wins, like `match`.

```rust
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

let n = square!(2 + 3);  // 25
```

### Fragment types

| Pattern | Matches | Example |
|---------|---------|---------|
| `$x:expr` | an expression | `2 + 3`, `foo()` |
| `$n:ident` | a name | `greet`, `Meters` |
| `$t:ty` | a type | `f64`, `Vec<String>` |
| `$l:literal` | a literal | `42`, `"hi"` |
| `$b:block` | a block | `{ ... }` |
| `$p:pat` | a pattern | `Some(x)` |
| `$tt:tt` | one token tree | almost anything |

### Repetition

| Syntax | Meaning |
|--------|---------|
| `$( ... ),*` | zero or more, separated by `,` |
| `$( ... ),+` | one or more, separated by `,` |
| `$( ... )?` | zero or one |

Use the same `$( ... )*` in the output to repeat code once per match:

```rust
macro_rules! my_vec {
    ( $( $x:expr ),* ) => {{
        let mut v = Vec::new();
        $( v.push($x); )*
        v
    }};
}

let v = my_vec![1, 2, 3];
```

Why `{{ ... }}`? The outer braces belong to the rule, the inner ones make a
block, so the macro can use `let` and return a value.

## Procedural macros

These are written in Rust code (not patterns) and live in a separate crate.
You won't write them yet, but you already use all three kinds:

| Kind | Looks like | Example in this repo |
|------|-----------|----------------------|
| **Derive** | `#[derive(...)]` on a struct or enum | `#[derive(Debug)]`, `#[derive(Serialize)]` |
| **Attribute** | `#[name]` on an item | `#[tokio::main]` |
| **Function-like** | `name!(...)` | `serde_json::json!({ ... })` |

## Useful built-in macros

| Macro | What it does |
|-------|--------------|
| `println!`, `eprintln!`, `format!`, `write!` | formatting (lesson 02) |
| `vec!` | create a `Vec` |
| `dbg!(expr)` | print file, line and value to stderr, then return the value |
| `assert!(cond)` | panic if `cond` is false |
| `assert_eq!(a, b)` | panic if `a != b`, showing both values |
| `matches!(value, pattern)` | `true` if the value fits the pattern |
| `todo!()` | placeholder for unfinished code (panics when run) |
| `unreachable!()` | marks code that should never run (panics if it does) |

## Run it

```bash
cargo run --bin 33_macros
```

To see what a macro expands into, install
[`cargo-expand`](https://github.com/dtolnay/cargo-expand):

```bash
cargo install cargo-expand
cargo expand --bin 33_macros
```

## Try it yourself

- Write `min!` like `max!`.
- Write `cube!($x:expr)` and test it with `cube!(1 + 1)`.
- Use `make_greeter!` to make a `greet_japanese` function.
- Uncomment the `todo!()` line and run it.
