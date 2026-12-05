# 09 - Ownership

Rust's special way to manage memory without a garbage collector.

## The 3 rules

1. Each value has **one owner** (a variable).
2. There can be only **one owner at a time**.
3. When the owner goes **out of scope**, the value is **dropped** (freed).

## Move vs Copy

```rust
let s1 = String::from("hello");
let s2 = s1;         // MOVE: s1 can't be used anymore

let a = 5;
let b = a;           // COPY: a and b both work
```

- **Move**: heap data like `String` and `Vec`. The old variable becomes invalid.
- **Copy**: simple values like `i32`, `f64`, `bool`, `char`. Both stay valid.
- `.clone()` makes a full copy of heap data when you need one.

## Functions

- Passing a `String` into a function **moves** it into the function.
- Returning a value **moves** it back out to the caller.
- Moving values in and out all the time is annoying, so the next lesson
  shows **references**.

## Run it

```bash
cargo run --bin 09_ownership
```

## Try it yourself

- Uncomment the `// ERROR` lines one at a time and read the compiler messages.
