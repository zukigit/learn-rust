fn main() {
    // Rule 1: each value has one owner.
    let s1 = String::from("hello");

    // Rule 2: when you assign a String to another variable, it MOVES.
    // `s1` is no longer valid after this line.
    let s2 = s1;
    // println!("{}", s1); // ERROR: value borrowed here after move
    println!("s2 = {}", s2);

    // Use `.clone()` if you really want a copy.
    let s3 = s2.clone();
    println!("s2 = {}, s3 = {}", s2, s3);

    // Simple types (numbers, bool, char) are COPIED, not moved.
    let a = 5;
    let b = a;
    println!("a = {}, b = {}", a, b); // both still work

    // Passing a String to a function also moves it.
    let name = String::from("Harry");
    take_ownership(name);
    // println!("{}", name); // ERROR: `name` was moved into the function

    // A function can give ownership back by returning the value.
    let word = give_ownership();
    println!("got back: {}", word);

    // Rule 3: when the owner goes out of scope, the value is dropped (freed).
    {
        let temp = String::from("temporary");
        println!("inside block: {}", temp);
    } // `temp` is dropped here
    // println!("{}", temp); // ERROR: `temp` does not exist here
}

fn take_ownership(text: String) {
    println!("I own: {}", text);
} // `text` is dropped here

fn give_ownership() -> String {
    String::from("a new string")
}
