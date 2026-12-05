# 23 - Iterators

Process a list of items step by step.

## Key ideas

- `.iter()` creates an iterator over a collection.
- Iterators are **lazy**: nothing happens until you use the result
  (with `collect`, `sum`, a `for` loop, etc.).
- You can **chain** many steps: `.filter(...).map(...).collect()`.
- Most methods take a **closure** (see lesson 22).

## Common methods

| Method          | What it does                              |
|-----------------|-------------------------------------------|
| `map(f)`        | change each item                          |
| `filter(f)`     | keep items where `f` is true              |
| `collect()`     | turn the iterator into a `Vec` (etc.)     |
| `sum()`         | add all items                             |
| `count()`       | number of items                           |
| `max()` `min()` | largest / smallest (returns Option)       |
| `find(f)`       | first matching item (returns Option)      |
| `any(f)`        | `true` if at least one matches            |
| `all(f)`        | `true` if every item matches              |
| `enumerate()`   | gives `(index, item)` pairs               |

## Example

```rust
let nums = vec![1, 2, 3, 4];
let result: Vec<i32> = nums.iter()
    .filter(|x| *x % 2 == 0)
    .map(|x| x * 10)
    .collect();
// [20, 40]
```

## Run it

```bash
cargo run --bin 23_iterators
```

## Try it yourself

- Get the sum of the squares of all numbers from 1 to 10.
- Turn `vec!["a", "b"]` into `vec!["A", "B"]`.
