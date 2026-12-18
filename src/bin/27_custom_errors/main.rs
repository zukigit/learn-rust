use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

// The same lesson written with the `thiserror` and `anyhow` crates.
mod with_crates;

// In lesson 16 errors were plain `String`s.
// Real programs use an ENUM, so the caller can tell errors apart.
#[derive(Debug)]
enum ToolError {
    UnknownTool(String),
    MissingArgument(&'static str),
    BadNumber(ParseIntError),
}

// Display = the message a human reads.
impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ToolError::UnknownTool(name) => write!(f, "unknown tool '{}'", name),
            ToolError::MissingArgument(arg) => write!(f, "missing argument '{}'", arg),
            ToolError::BadNumber(e) => write!(f, "bad number: {}", e),
        }
    }
}

// Mark it as a "real" error type. Debug + Display is all it needs.
impl Error for ToolError {}

// `From` lets the `?` operator convert errors automatically.
// Now `"abc".parse::<i64>()?` turns a ParseIntError into a ToolError.
impl From<ParseIntError> for ToolError {
    fn from(e: ParseIntError) -> Self {
        ToolError::BadNumber(e)
    }
}

fn call_tool(name: &str, args: &[&str]) -> Result<i64, ToolError> {
    let first = args.first().ok_or(ToolError::MissingArgument("a"))?;
    let second = args.get(1).ok_or(ToolError::MissingArgument("b"))?;
    let a: i64 = first.parse()?; // ParseIntError -> ToolError via From
    let b: i64 = second.parse()?;

    match name {
        "add" => Ok(a + b),
        "mul" => Ok(a * b),
        other => Err(ToolError::UnknownTool(other.to_string())),
    }
}

// `Box<dyn Error>` = "any error type". Handy in `main` or quick code.
// `?` works with ANY error that implements `Error`.
fn run() -> Result<(), Box<dyn Error>> {
    let result = call_tool("add", &["2", "3"])?;
    println!("add(2, 3) = {}", result);

    let port: u16 = "8080".parse()?; // a different error type, still fine
    println!("port = {}", port);
    Ok(())
}

fn main() {
    let calls: [(&str, &[&str]); 4] = [
        ("add", &["2", "3"]),
        ("mul", &["4"]),
        ("add", &["x", "1"]),
        ("div", &["1", "2"]),
    ];

    for (name, args) in calls {
        match call_tool(name, args) {
            Ok(v) => println!("{}{:?} = {}", name, args, v),
            // We can react differently to each kind of error.
            Err(ToolError::UnknownTool(n)) => println!("please register '{}' first", n),
            Err(e) => println!("{}{:?} failed: {}", name, args, e),
        }
    }

    // `main` itself can also return Result<(), Box<dyn Error>>.
    if let Err(e) = run() {
        println!("run failed: {}", e);
    }

    println!();
    println!("--- with thiserror + anyhow ---");
    with_crates::demo();
}
