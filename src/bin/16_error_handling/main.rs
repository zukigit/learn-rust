// `Result<T, E>` is used for operations that can fail:
//   Ok(value) -> success
//   Err(error) -> failure

fn parse_age(text: &str) -> Result<u8, String> {
    match text.parse::<u8>() {
        Ok(age) => Ok(age),
        Err(_) => Err(format!("'{}' is not a valid age", text)),
    }
}

fn check_adult(age: u8) -> Result<u8, String> {
    if age >= 18 {
        Ok(age)
    } else {
        Err(String::from("too young"))
    }
}

// The `?` operator: if the result is Err, return the error right away.
// If it is Ok, take the value out and continue.
fn parse_adult_age(text: &str) -> Result<u8, String> {
    let age = parse_age(text)?;
    let adult = check_adult(age)?;
    Ok(adult)
}

fn main() {
    // Handle Result with `match`.
    match parse_age("25") {
        Ok(age) => println!("age is {}", age),
        Err(e) => println!("error: {}", e),
    }

    match parse_age("abc") {
        Ok(age) => println!("age is {}", age),
        Err(e) => println!("error: {}", e),
    }

    // Using `?` inside a function.
    for input in ["30", "12", "hello"] {
        match parse_adult_age(input) {
            Ok(age) => println!("{} -> OK, adult age {}", input, age),
            Err(e) => println!("{} -> Error: {}", input, e),
        }
    }

    // Default value on error.
    let age = parse_age("oops").unwrap_or(0);
    println!("age with default = {}", age);

    // `panic!` stops the program immediately. Use only for bugs.
    // panic!("something went very wrong");
}
