# 21 - Generics

Write code once that works for many types.

## Key ideas

- `<T>` is a **type parameter**: a placeholder for a real type.
- Use generics in functions, structs, enums and `impl` blocks.
- **Trait bounds** limit which types are allowed:
  `T: PartialOrd` means "T must support `<` and `>`".
- Join bounds with `+`: `T: PartialOrd + Copy`.
- You already used generics: `Vec<T>`, `Option<T>`, `Result<T, E>`.

## Example

```rust
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut biggest = list[0];
    for &item in list {
        if item > biggest { biggest = item; }
    }
    biggest
}

largest(&[1, 5, 3]);       // 5
largest(&['a', 'z', 'm']); // 'z'

struct Point<T> { x: T, y: T }
let p = Point { x: 1.0, y: 2.0 };
```

## Run it

```bash
cargo run --bin 21_generics
```

## Try it yourself

- Write `fn smallest<T: PartialOrd + Copy>(list: &[T]) -> T`.
- Add a method `fn swap(self) -> Pair<B, A>` to `Pair`.
