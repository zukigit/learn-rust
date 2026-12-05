fn main() {
    // ----- Scalar types (one value) -----

    // Integers: i = signed (can be negative), u = unsigned (0 or more).
    let a: i32 = -42;
    let b: u8 = 255; // u8 range is 0..=255
    println!("integers: {} {}", a, b);

    // Floating point numbers.
    let price: f64 = 9.99;
    println!("float: {}", price);

    // Boolean.
    let is_ready: bool = true;
    println!("bool: {}", is_ready);

    // Character (single quotes, one Unicode character).
    let letter: char = 'R';
    let emoji: char = '🦀';
    println!("chars: {} {}", letter, emoji);

    // Converting text to a number with `parse`.
    let guess: i32 = "42".parse().expect("not a number");
    println!("parsed: {}", guess);

    // Converting between number types with `as`.
    let big: i32 = 300;
    let small = big as f64 / 2.0;
    println!("converted: {}", small);

    // ----- Compound types (many values) -----

    // Tuple: fixed size, can mix types.
    let person: (&str, u8) = ("Harry", 20);
    println!("tuple: {} is {}", person.0, person.1);

    // Destructure a tuple into variables.
    let (name, age) = person;
    println!("destructured: {} {}", name, age);

    // Array: fixed size, all the same type.
    let numbers: [i32; 3] = [10, 20, 30];
    println!("array: {:?}, first = {}, length = {}", numbers, numbers[0], numbers.len());

    // Array with the same value repeated.
    let zeros = [0; 5];
    println!("zeros: {:?}", zeros);
}
