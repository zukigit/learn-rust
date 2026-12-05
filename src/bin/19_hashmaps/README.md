# 19 - HashMaps

Store values by a key, like a dictionary.

## Key ideas

- `HashMap<K, V>` maps a **key** to a **value**.
- You must import it: `use std::collections::HashMap;`
- Each key is unique. Inserting the same key again replaces the value.
- The order of items is **not** guaranteed.

## Common methods

| Code                              | What it does                          |
|-----------------------------------|---------------------------------------|
| `map.insert(k, v)`                | add or replace                        |
| `map.get(&k)`                     | get value as `Option`                 |
| `map.contains_key(&k)`            | `true` if key exists                  |
| `map.remove(&k)`                  | remove a pair                         |
| `map.entry(k).or_insert(v)`       | insert `v` only if `k` is missing     |
| `for (k, v) in &map`              | loop over all pairs                   |

## Example: counting words

```rust
let mut counts = HashMap::new();
for word in "a b a".split_whitespace() {
    *counts.entry(word).or_insert(0) += 1;
}
// {"a": 2, "b": 1}
```

## Run it

```bash
cargo run --bin 19_hashmaps
```

## Try it yourself

- Count how many times each letter appears in `"hello"`.
