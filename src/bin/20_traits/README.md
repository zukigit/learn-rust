# 20 - Traits

Shared behavior between different types.

## Key ideas

- A **trait** is a list of methods a type must have.
  (Similar to an "interface" in other languages.)
- `impl TraitName for TypeName { ... }` implements a trait for a type.
- Traits can have **default methods** that types get for free.
- `&impl Speak` as a parameter means "any type that implements `Speak`".
- `Box<dyn Speak>` lets you store different types in one list.
- You already used traits: `Debug` and `Display` are traits!

## Example

```rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

fn introduce(animal: &impl Speak) {
    println!("{}", animal.speak());
}
```

## Run it

```bash
cargo run --bin 20_traits
```

## Try it yourself

- Add a `Cow` struct that implements `Speak`.
- Make a trait `Area` with `fn area(&self) -> f64` for `Circle` and `Square`.
