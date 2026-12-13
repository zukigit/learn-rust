// This whole file IS the `greetings` module.
// `main.rs` loads it with `mod greetings;` (note the semicolon).
// No `mod greetings { ... }` wrapper is needed here: the file is the block.

pub fn hello(name: &str) -> String {
    format!("Hello, {}!", name)
}

pub fn goodbye(name: &str) -> String {
    format!("Goodbye, {}{}", name, punctuation())
}

// Private: only code in this file can use it.
fn punctuation() -> &'static str {
    "!"
}
