# 25 - Lifetimes

How Rust makes sure a reference never outlives the data it points to.

## Key ideas

- A **lifetime** is a name for "how long a reference is valid". Written `'a`.
- Usually Rust infers lifetimes for you (**elision**). You write them only when
  it can't decide which input an output borrows from.
- `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str` means:
  the result is valid as long as both inputs are.
- A struct that **holds a reference** must declare a lifetime:
  `struct Request<'a> { method: &'a str }`.
- `'static` means "lives for the whole program" (e.g. string literals).
- Easy escape hatch: store owned data (`String`, `Vec<T>`) instead of references.

## Example

```rust
struct Request<'a> {
    method: &'a str,
}

let line = String::from("ping");
let req = Request { method: &line };
// `req` cannot be used after `line` is dropped.
```

## Run it

```bash
cargo run --bin 25_lifetimes
```

## Try it yourself

- Remove `<'a>` from `longest` and read the compiler error.
- Add `drop(line);` before `println!("{:?}", req);` and see what happens.
