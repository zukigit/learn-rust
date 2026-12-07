// A lifetime tells Rust how long a reference is valid.
// Most of the time Rust figures it out alone ("lifetime elision").
// You only write them when Rust cannot guess.

// Two input references, one output reference.
// Which input does the output borrow from? Rust can't know, so we say:
// "the result lives as long as BOTH `a` and `b` are alive" -> 'a
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

// Only one input reference: Rust guesses the output borrows from it.
// No lifetime needed here.
fn first_word(text: &str) -> &str {
    text.split(' ').next().unwrap_or("")
}

// A struct that HOLDS a reference needs a lifetime.
// It means: a `Request` cannot outlive the text it points to.
#[derive(Debug)]
struct Request<'a> {
    method: &'a str,
    body: &'a str,
}

impl<'a> Request<'a> {
    // Parse "method:body" without copying any text.
    fn parse(line: &'a str) -> Option<Request<'a>> {
        let (method, body) = line.split_once(':')?;
        Some(Request { method, body })
    }
}

// `'static` = lives for the whole program. String literals are 'static.
const SERVER_NAME: &'static str = "demo-server";

fn main() {
    let a = String::from("hello");
    let b = String::from("hi");
    println!("longest = {}", longest(&a, &b));

    println!("first word = {}", first_word("tools list now"));

    let line = String::from("tools/call:add 2 3");
    if let Some(req) = Request::parse(&line) {
        println!("{:?}", req);
        println!("method = {}, body = {}", req.method, req.body);
    }
    // drop(line); // ERROR if `req` were still used after this line

    println!("server = {}", SERVER_NAME);

    // Owned types (String) avoid lifetimes entirely.
    // When in doubt in a struct, store `String` instead of `&str`.
}
