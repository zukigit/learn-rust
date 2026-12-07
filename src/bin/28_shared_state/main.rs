use std::collections::HashMap;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    // ---------- Threads ----------
    // `thread::spawn` runs a closure on a new thread.
    // `move` gives the closure ownership of what it uses.
    let name = String::from("worker");
    let handle = thread::spawn(move || {
        println!("hello from {}", name);
        42
    });
    // `join` waits for the thread to finish and gives back its result.
    let answer = handle.join().unwrap();
    println!("thread returned {}", answer);

    // ---------- Arc<Mutex<T>> ----------
    // Arc   = Rc that is safe to share between threads.
    // Mutex = only ONE thread can touch the data at a time.
    // Together: shared, mutable state. This is how a server keeps state.
    let call_counts: Arc<Mutex<HashMap<String, u32>>> = Arc::new(Mutex::new(HashMap::new()));

    let mut handles = Vec::new();
    for i in 0..5 {
        let counts = Arc::clone(&call_counts); // each thread gets its own Arc
        handles.push(thread::spawn(move || {
            let tool = if i % 2 == 0 { "add" } else { "echo" };
            // `lock()` waits until the mutex is free.
            // The lock is released when `map` goes out of scope.
            let mut map = counts.lock().unwrap();
            *map.entry(tool.to_string()).or_insert(0) += 1;
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("call counts = {:?}", call_counts.lock().unwrap());

    // ---------- Channels ----------
    // mpsc = "multiple producer, single consumer".
    // Threads send messages instead of sharing memory.
    let (tx, rx) = mpsc::channel();
    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(10 * id));
            tx.send(format!("request #{} done", id)).unwrap();
        });
    }
    drop(tx); // close our copy so the loop below ends when workers finish

    for message in rx {
        println!("got: {}", message);
    }
}
