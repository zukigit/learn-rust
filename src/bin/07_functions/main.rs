// A function with no inputs and no output.
fn say_hello() {
    println!("Hello!");
}

// A function with inputs (parameters). Types are required.
fn greet(name: &str, age: u8) {
    println!("{} is {} years old", name, age);
}

// A function that returns a value. `-> i32` is the return type.
// The last line WITHOUT a semicolon is the return value.
fn add(a: i32, b: i32) -> i32 {
    a + b
}

// You can also use `return` to exit early.
fn is_even(n: i32) -> bool {
    if n % 2 == 0 {
        return true;
    }
    false
}

fn main() {
    say_hello();
    greet("Harry", 20);

    let sum = add(3, 4);
    println!("3 + 4 = {}", sum);

    println!("is 10 even? {}", is_even(10));
    println!("is 7 even?  {}", is_even(7));

    // A block `{ }` is also an expression and gives back a value.
    let y = {
        let x = 3;
        x * 2 // no semicolon -> this is the value of the block
    };
    println!("y = {}", y);
}
