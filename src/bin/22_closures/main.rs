fn main() {
    // A closure is a small function without a name.
    let add = |a: i32, b: i32| a + b;
    println!("add(2, 3) = {}", add(2, 3));

    // Types can usually be left out.
    let square = |x| x * x;
    println!("square(4) = {}", square(4));

    // Use `{ }` for more than one line.
    let greet = |name: &str| {
        let message = format!("Hello, {}!", name);
        message
    };
    println!("{}", greet("Harry"));

    // Closures can USE variables from around them (normal functions can't).
    let bonus = 10;
    let add_bonus = |score: i32| score + bonus;
    println!("50 + bonus = {}", add_bonus(50));

    // A closure that changes an outside variable must be `mut`.
    let mut counter = 0;
    let mut increment = || counter += 1;
    increment();
    increment();
    println!("counter = {}", counter);

    // `move` makes the closure take ownership of the variables it uses.
    let name = String::from("Rust");
    let say_name = move || println!("I own: {}", name);
    say_name();
    // println!("{}", name); // ERROR: `name` was moved into the closure

    // Pass a closure into a function.
    let result = apply_twice(|x| x + 3, 10);
    println!("apply_twice(+3, 10) = {}", result);
}

// `impl Fn(i32) -> i32` means "any closure that takes i32 and returns i32".
fn apply_twice(f: impl Fn(i32) -> i32, value: i32) -> i32 {
    f(f(value))
}
