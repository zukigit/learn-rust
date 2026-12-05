fn main() {
    let name = String::from("Harry");

    // `&name` BORROWS the value. Ownership does not move.
    let len = get_length(&name);
    println!("'{}' has {} letters", name, len); // `name` still works

    // A mutable reference `&mut` lets a function change the value.
    let mut greeting = String::from("Hello");
    add_world(&mut greeting);
    println!("{}", greeting);

    // Rule: you can have MANY immutable references...
    let r1 = &greeting;
    let r2 = &greeting;
    println!("{} and {}", r1, r2);

    // ...OR ONE mutable reference, but not both at the same time.
    let r3 = &mut greeting;
    r3.push('!');
    println!("{}", r3);
}

// Takes a reference. It can read `text`, but does not own it.
fn get_length(text: &String) -> usize {
    text.len()
}

// Takes a mutable reference. It can change `text`.
fn add_world(text: &mut String) {
    text.push_str(", world");
}
