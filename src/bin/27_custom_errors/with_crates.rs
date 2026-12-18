// The SAME ideas as main.rs, but using two popular crates:
// - `thiserror` writes Display, Error and From for our enum.
// - `anyhow` gives us one "any error" type, like Box<dyn Error> but better.
use anyhow::{Context, bail};
use std::num::ParseIntError;
use thiserror::Error;

// ---------- thiserror ----------
// Compare with main.rs: no hand-written `impl Display`, `impl Error` or `impl From`.
#[derive(Debug, Error)]
pub enum ToolError {
    #[error("unknown tool '{0}'")] // the Display message, {0} = first field
    UnknownTool(String),

    #[error("missing argument '{0}'")]
    MissingArgument(&'static str),

    // #[from] writes `impl From<ParseIntError>` AND marks it as the "source"
    // (the cause). So we don't put {0} in the message: anyhow's {:#} and {:?}
    // already print the cause, and it would show up twice.
    #[error("bad number")]
    BadNumber(#[from] ParseIntError),
}

// Exactly the same function body as in main.rs.
fn call_tool(name: &str, args: &[&str]) -> Result<i64, ToolError> {
    let first = args.first().ok_or(ToolError::MissingArgument("a"))?;
    let second = args.get(1).ok_or(ToolError::MissingArgument("b"))?;
    let a: i64 = first.parse()?; // still converted by `?`, thanks to #[from]
    let b: i64 = second.parse()?;

    match name {
        "add" => Ok(a + b),
        "mul" => Ok(a * b),
        other => Err(ToolError::UnknownTool(other.to_string())),
    }
}

// ---------- anyhow ----------
// `anyhow::Result<T>` is short for `Result<T, anyhow::Error>`.
fn parse_port(text: &str) -> anyhow::Result<u16> {
    // `.with_context()` adds a message and keeps the original error underneath.
    let port: u16 = text
        .parse()
        .with_context(|| format!("'{}' is not a valid port", text))?;

    if port == 0 {
        bail!("port can't be 0"); // return an error right away
    }
    Ok(port)
}

pub fn demo() {
    // thiserror: the caller can still match on each KIND of error.
    match call_tool("div", &["1", "2"]) {
        Ok(v) => println!("div = {}", v),
        Err(ToolError::UnknownTool(n)) => println!("please register '{}' first", n),
        Err(e) => println!("failed: {}", e),
    }

    // anyhow: we don't match on kinds, we just check Ok / Err.
    for text in ["8080", "abc", "0"] {
        match parse_port(text) {
            Ok(port) => println!("port = {}", port),
            Err(e) => println!("error: {}", e),
        }
    }

    // Other ways to check an anyhow::Result.
    if parse_port("abc").is_err() {
        println!("'abc' is not a port");
    }
    let port = parse_port("abc").unwrap_or(8080); // fallback value
    println!("port with fallback = {}", port);

    // A thiserror error goes into anyhow with `?` or `.context()`.
    // Three ways to print an anyhow error:
    if let Err(e) = call_tool("mul", &["x", "2"]).context("calling mul") {
        println!("{{}}   -> {}", e); // only the top message
        println!("{{:#}} -> {:#}", e); // the whole chain on one line
        println!("{{:?}} -> {:?}", e); // multi-line "Caused by:" report
    }
}
