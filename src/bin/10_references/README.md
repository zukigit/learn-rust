# 10 - References and Borrowing

How to use a value without taking ownership.

## Key ideas

- `&value` creates a **reference**. This is called **borrowing**.
- The owner keeps ownership. The borrower only uses it for a while.
- `&T` is an immutable reference: you can read but not change.
- `&mut T` is a mutable reference: you can read and change.
  The variable itself must also be `mut`.

## The borrowing rules

At any time, you can have **either**:

- many immutable references (`&T`), **or**
- exactly one mutable reference (`&mut T`).

References must always point to valid data.

## Example

```rust
fn get_length(text: &String) -> usize {
    text.len()
}

let name = String::from("Harry");
let len = get_length(&name);   // borrow
println!("{} {}", name, len);  // name still works!
```

## Run it

```bash
cargo run --bin 10_references
```

## Try it yourself

- Create two `&mut` references to the same value and use both. Read the error.
- Write `fn make_upper(text: &mut String)` that makes the text uppercase.
