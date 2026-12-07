# 31 - Async with Tokio

How to do many things at once without one thread per task.

## Adding the crate

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

Rust has `async`/`await` built in, but you need a **runtime** to run async
code. [Tokio](https://tokio.rs) is the most used one.

## Key ideas

- `async fn` returns a **future**. Nothing runs until you `.await` it.
- `.await` pauses the current task (not the thread) until the result is ready.
- `#[tokio::main]` turns `async fn main` into a real `main` with a runtime.
- `tokio::join!(f1, f2)` runs futures **concurrently** and waits for all.
- `tokio::spawn(async move { ... })` starts a background **task**.
  Its data must be owned (`move`, `Arc::clone`) - it needs `'static` data.
- Use `tokio::time::sleep`, **not** `std::thread::sleep`, inside async code.
- Shared state: `Arc<tokio::sync::Mutex<T>>`, and `.lock().await`.
- `tokio::sync::mpsc` channels work like lesson 28's, with `.await`.

## Example

```rust
async fn hello() -> String {
    "hi".to_string()
}

#[tokio::main]
async fn main() {
    let text = hello().await;
    println!("{}", text);
}
```

## Run it

```bash
cargo run --bin 31_async_tokio
```

## Try it yourself

- Remove the `.await` after `fetch("a", 100)` and read the warning.
- Use `tokio::join!` with three futures of different lengths. How long does it take?
- Replace `tokio::time::sleep` with `std::thread::sleep` in the `join!` part and compare the time.
