# 26 - Smart Pointers

Pointers that own their data and add extra abilities.

## Key ideas

| Type          | What it does                                      |
|---------------|---------------------------------------------------|
| `Box<T>`      | Puts a value on the heap. One owner.              |
| `Box<dyn Trait>` | Holds any type that implements `Trait`.        |
| `Rc<T>`       | Many owners, counts references. Single thread.    |
| `RefCell<T>`  | Mutate through a shared reference (checked at runtime). |
| `Arc<T>`      | Like `Rc`, but safe across threads (lesson 28).   |

- `Rc::clone(&x)` does **not** copy the data, it only adds 1 to a counter.
- The data is dropped when the last owner is dropped.
- `RefCell::borrow()` / `borrow_mut()` panic if you break the borrow rules.

## Example

```rust
let mut tools: HashMap<String, Box<dyn Tool>> = HashMap::new();
tools.insert("double".to_string(), Box::new(Double));

if let Some(tool) = tools.get("double") {
    println!("{}", tool.run(7));
}
```

## Run it

```bash
cargo run --bin 26_smart_pointers
```

## Try it yourself

- Add a `Negate` tool and register it.
- Call `borrow_mut()` twice at the same time on `counter` and see the panic.
