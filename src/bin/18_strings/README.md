# 18 - Strings

Working with text.

## Two string types

| Type     | Owned? | Can change? | Example                  |
|----------|--------|-------------|--------------------------|
| `&str`   | no     | no          | `"hello"`                |
| `String` | yes    | yes         | `String::from("hello")`  |

- Convert `&str` to `String`: `"hi".to_string()` or `String::from("hi")`.
- Get `&str` from `String`: `&my_string`.

## Common methods

| Code                    | Result                         |
|-------------------------|--------------------------------|
| `s.push_str("abc")`     | add text to the end            |
| `s.push('c')`           | add one character              |
| `format!("{}{}", a, b)` | build a new String             |
| `s.len()`               | length in bytes                |
| `s.trim()`              | remove spaces at both ends     |
| `s.to_uppercase()`      | UPPERCASE                      |
| `s.contains("x")`       | `true` if it has `"x"`         |
| `s.replace("a", "b")`   | replace text                   |
| `s.split_whitespace()`  | split into words               |
| `s.chars()`             | go through each character      |

## Note

You **cannot** use `s[0]` to get a character, because Rust strings are UTF-8
and one character can be more than one byte. Use `s.chars()` instead.

## Run it

```bash
cargo run --bin 18_strings
```

## Try it yourself

- Count how many words are in a sentence.
- Reverse a string using `.chars().rev()`.
