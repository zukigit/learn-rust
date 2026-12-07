use std::io::{self, BufRead, Write};

// Handle one line of input and return the reply.
fn handle(line: &str) -> String {
    // split_once splits at the first space: "add 2 3" -> ("add", "2 3")
    let (command, rest) = line.split_once(' ').unwrap_or((line, ""));
    match command {
        "echo" => rest.to_string(),
        "upper" => rest.to_uppercase(),
        "add" => {
            let sum: Result<i64, _> = rest.split_whitespace().map(|n| n.parse::<i64>()).sum();
            match sum {
                Ok(total) => total.to_string(),
                Err(e) => format!("error: {}", e),
            }
        }
        "" => String::from("(empty line)"),
        other => format!("error: unknown command '{}'", other),
    }
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    // stderr is for logs. stdout is for real output.
    eprintln!("[log] ready. commands: echo, upper, add, quit. Ctrl+D to exit.");

    // `lines()` gives one line at a time until the input ends (EOF).
    // `lock()` takes stdin once instead of on every read (faster).
    for line in stdin.lock().lines() {
        let line = line?; // reading can fail -> io::Error
        let line = line.trim();

        if line == "quit" {
            break;
        }

        eprintln!("[log] received: {:?}", line);
        let reply = handle(line);

        // `writeln!` writes to any writer. stdout is buffered,
        // so call `flush()` to make sure the reply is sent NOW.
        writeln!(stdout, "{}", reply)?;
        stdout.flush()?;
    }

    eprintln!("[log] bye");
    Ok(())
}
