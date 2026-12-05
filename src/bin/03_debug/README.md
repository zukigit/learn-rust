# 03 - Debug Printing

How to print structs and other values for debugging.

## Key ideas

- Your own types **cannot** be printed with `{}` or `{:?}` by default.
- Add `#[derive(Debug)]` above the struct to make `{:?}` work.
- `{:?}`  prints in one line.
- `{:#?}` prints in a "pretty" multi-line format.
- Built-in types like numbers, strings and `Vec` already support Debug.

## Example

```rust
#[derive(Debug)]
struct Person {
    name: String,
    age: u8,
}

let p = Person { name: String::from("Harry"), age: 20 };
println!("{:?}", p);  // Person { name: "Harry", age: 20 }
```

## Run it

```bash
cargo run --bin 03_debug
```

## Try it yourself

- Remove `#[derive(Debug)]` and read the compiler error.
- Add a new field `city` to `Person`.
