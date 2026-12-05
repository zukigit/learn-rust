# 17 - Vectors

A list that can grow and shrink.

## Key ideas

- `Vec<T>` stores many values of the **same type**.
- Unlike arrays, a vector's size can change.
- Create: `Vec::new()` or `vec![1, 2, 3]`.
- The vector must be `mut` to add or remove items.

## Common methods

| Code              | What it does                         |
|-------------------|--------------------------------------|
| `v.push(x)`       | add `x` to the end                   |
| `v.pop()`         | remove the last item (returns Option)|
| `v[i]`            | get item at `i` (crashes if missing) |
| `v.get(i)`        | get item at `i` as `Option`          |
| `v.len()`         | number of items                      |
| `v.is_empty()`    | `true` if no items                   |
| `v.contains(&x)`  | `true` if `x` is in the list         |

## Looping

```rust
for item in &v { }      // read each item
for item in &mut v { }  // change each item (use *item)
```

## Run it

```bash
cargo run --bin 17_vectors
```

## Try it yourself

- Make a vector of 5 scores and print the total and the average.
