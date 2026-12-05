# 11 - Slices

How to refer to part of a string or array.

## Key ideas

- A **slice** is a reference to a part of a collection. It does not own data.
- `&text[start..end]` takes from `start` up to (not including) `end`.
- `&str` is a **string slice**. String literals like `"hi"` are `&str`.
- `&[i32]` is an **array slice**.

| Syntax        | Meaning                |
|---------------|------------------------|
| `&s[0..5]`    | index 0 to 4           |
| `&s[..5]`     | from start to 4        |
| `&s[6..]`     | from 6 to the end      |
| `&s[..]`      | everything             |

## Tip

Write functions that take `&str` instead of `&String`.
Then they work with both `String` values and string literals.

```rust
fn first_word(s: &str) -> &str { ... }

first_word(&my_string);    // works
first_word("hello there"); // also works
```

## Run it

```bash
cargo run --bin 11_slices
```

## Try it yourself

- Write `fn last_word(s: &str) -> &str`.
