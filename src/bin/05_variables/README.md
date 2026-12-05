# 05 - Variables

How to store values.

## Key ideas

- `let` creates a variable.
- Variables are **immutable** by default (you can't change them).
- `let mut` makes a variable **mutable** (you can change it).
- `const` is always immutable, needs a type, and uses `UPPER_CASE` names.
- **Shadowing**: using `let` again with the same name makes a new variable.
  It can even have a different type.

## Example

```rust
const MAX_SCORE: u32 = 100;

let x = 5;          // immutable
let mut count = 10; // mutable
count = 20;         // OK

let x = x + 1;      // shadowing, x is now 6
```

## Run it

```bash
cargo run --bin 05_variables
```

## Try it yourself

- Remove `mut` from `count` and read the error.
- Shadow a variable to change it from a number to a string.
