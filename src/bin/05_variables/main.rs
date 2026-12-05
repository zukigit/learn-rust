// A constant: always immutable, type is required, name in UPPER_CASE.
const MAX_SCORE: u32 = 100;

fn main() {
    // Variables are immutable (cannot change) by default.
    let x = 5;
    println!("x = {}", x);
    // x = 6; // ERROR: cannot assign twice to immutable variable

    // Add `mut` to make a variable mutable (can change).
    let mut count = 10;
    println!("count before = {}", count);
    count = 20;
    println!("count after  = {}", count);

    // Using a constant.
    println!("MAX_SCORE = {}", MAX_SCORE);

    // Shadowing: create a NEW variable with the same name.
    let x = x + 1;
    println!("x after shadowing = {}", x);

    // Shadowing can even change the type.
    let text = "hello";
    let text = text.len();
    println!("text is now a number: {}", text);
}
