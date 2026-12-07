use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, Mutex};
use tokio::time::sleep;

// An `async fn` does not run when called. It returns a "future".
// The future runs only when you `.await` it.
async fn fetch(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await; // waits WITHOUT blocking the thread
    format!("{} done after {}ms", name, ms)
}

// Shared state for async code: Arc + tokio's Mutex.
#[derive(Default)]
struct Server {
    calls: Mutex<HashMap<String, u32>>,
}

impl Server {
    async fn call_tool(&self, name: &str) -> String {
        // tokio's lock is async: `.await` it.
        let mut calls = self.calls.lock().await;
        let count = calls.entry(name.to_string()).or_insert(0);
        *count += 1;
        format!("{} called {} time(s)", name, count)
    }
}

// `#[tokio::main]` starts the tokio runtime and runs our async main in it.
#[tokio::main]
async fn main() {
    // ---------- one after another ----------
    let start = Instant::now();
    let a = fetch("a", 100).await;
    let b = fetch("b", 100).await;
    println!("{} | {} | took {:?}", a, b, start.elapsed()); // ~200ms

    // ---------- at the same time ----------
    // `join!` waits for all futures, running them concurrently.
    let start = Instant::now();
    let (a, b) = tokio::join!(fetch("a", 100), fetch("b", 100));
    println!("{} | {} | took {:?}", a, b, start.elapsed()); // ~100ms

    // ---------- background tasks ----------
    // `tokio::spawn` runs a future as an independent task (like a light thread).
    // The future must own its data (`move`), so we clone the Arc.
    let server = Arc::new(Server::default());
    let mut handles = Vec::new();
    for tool in ["add", "echo", "add"] {
        let server = Arc::clone(&server);
        handles.push(tokio::spawn(async move { server.call_tool(tool).await }));
    }
    for h in handles {
        // `.await` on a JoinHandle gives Result<T, JoinError>.
        println!("{}", h.await.unwrap());
    }

    // ---------- channels ----------
    // A worker task receives requests and replies. Servers often look like this.
    let (tx, mut rx) = mpsc::channel::<String>(16);
    let worker = tokio::spawn(async move {
        // `recv()` returns None when every sender is dropped.
        while let Some(request) = rx.recv().await {
            println!("worker handled: {}", request);
        }
        println!("worker stopped");
    });
    for i in 1..=3 {
        tx.send(format!("request {}", i)).await.unwrap();
    }
    drop(tx); // no more senders -> worker loop ends
    worker.await.unwrap();
}
