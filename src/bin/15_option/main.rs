// Rust has no `null`. Instead it uses `Option<T>`:
//   Some(value) -> there is a value
//   None        -> there is no value

fn find_index(list: &[&str], target: &str) -> Option<usize> {
    for (i, item) in list.iter().enumerate() {
        if *item == target {
            return Some(i);
        }
    }
    None
}

fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 { None } else { Some(a / b) }
}

fn main() {
    let fruits = ["apple", "banana", "cherry"];

    // 1. Handle both cases with `match`.
    match find_index(&fruits, "banana") {
        Some(i) => println!("banana is at index {}", i),
        None => println!("banana not found"),
    }

    // 2. Handle only the Some case with `if let`.
    if let Some(i) = find_index(&fruits, "grape") {
        println!("grape is at index {}", i);
    } else {
        println!("grape not found");
    }

    // 3. Give a default value with `unwrap_or`.
    let result = divide(10.0, 0.0).unwrap_or(0.0);
    println!("10 / 0 (default 0) = {}", result);

    // 4. `unwrap` gets the value but CRASHES on None. Use carefully!
    let ok = divide(10.0, 2.0).unwrap();
    println!("10 / 2 = {}", ok);

    // Useful checks.
    let maybe: Option<i32> = Some(5);
    println!("is_some = {}, is_none = {}", maybe.is_some(), maybe.is_none());
}
