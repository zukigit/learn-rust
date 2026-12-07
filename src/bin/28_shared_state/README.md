# 28 - Threads and Shared State

How to run code at the same time and share data safely.

## Key ideas

- `thread::spawn(move || { ... })` runs a closure on a new thread.
- `handle.join()` waits for it and returns its result.
- `Arc<T>` = an `Rc` that works across threads ("atomic reference counted").
- `Mutex<T>` = only one thread can use the data at a time. Call `.lock()`.
- `Arc<Mutex<T>>` is the standard recipe for **shared, mutable state**.
- Channels (`mpsc::channel`) let threads **send messages** instead.
- Rust checks thread safety at compile time (`Send` / `Sync` traits).
  If it compiles, you have no data races.

## Example

```rust
let counter = Arc::new(Mutex::new(0));

let c = Arc::clone(&counter);
thread::spawn(move || {
    *c.lock().unwrap() += 1;
}).join().unwrap();

println!("{}", counter.lock().unwrap()); // 1
```

## Run it

```bash
cargo run --bin 28_shared_state
```

## Try it yourself

- Replace `Arc` with `Rc` and read the compiler error about `Send`.
- Make 10 threads each add 100 to a shared counter. Check the total is 1000.
