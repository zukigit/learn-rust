# 13 - Enums

A type whose value is **one of** a fixed list of choices.

## Key ideas

- `enum` lists all possible **variants**.
- Use a variant with `EnumName::Variant`.
- Variants can hold **no data**, **named fields**, or **values**.
- Enums can have methods with `impl`, just like structs.
- Enums work best together with `match` (next lesson).

## Example

```rust
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

let d = Direction::Up;
let m = Message::Write(String::from("hi"));
```

## Struct vs Enum

- **Struct**: has field A **and** field B **and** field C.
- **Enum**: is variant A **or** variant B **or** variant C.

## Run it

```bash
cargo run --bin 13_enums
```

## Try it yourself

- Make an enum `TrafficLight` with `Red`, `Yellow`, `Green`.
