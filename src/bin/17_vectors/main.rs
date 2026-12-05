fn main() {
    // A Vec is a list that can grow and shrink.
    let mut numbers: Vec<i32> = Vec::new();
    numbers.push(10);
    numbers.push(20);
    numbers.push(30);
    println!("numbers = {:?}", numbers);

    // Create with values using the `vec!` macro.
    let mut fruits = vec!["apple", "banana", "cherry"];
    println!("fruits = {:?}", fruits);

    // Read by index (crashes if the index is too big).
    println!("first fruit = {}", fruits[0]);

    // Safe read with `.get()` -> returns Option.
    match fruits.get(10) {
        Some(f) => println!("found {}", f),
        None => println!("no fruit at index 10"),
    }

    // Change a value.
    fruits[1] = "blueberry";

    // Remove the last item.
    let last = fruits.pop();
    println!("popped = {:?}", last);

    // Length and empty check.
    println!("len = {}, empty = {}", fruits.len(), fruits.is_empty());

    // Loop to read.
    for f in &fruits {
        println!("fruit: {}", f);
    }

    // Loop to change each item.
    for n in &mut numbers {
        *n *= 2; // `*` means "the value this reference points to"
    }
    println!("doubled = {:?}", numbers);

    // Check if it contains a value.
    println!("contains 40? {}", numbers.contains(&40));
}
