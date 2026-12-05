// `#[derive(Debug)]` lets us print a struct with `{:?}`.
#[derive(Debug)]
struct Person {
    name: String,
    age: u8,
}

fn main() {
    let person = Person {
        name: String::from("Harry"),
        age: 20,
    };

    // `{:?}` prints in one line.
    println!("{:?}", person);

    // `{:#?}` prints in "pretty" form, on many lines.
    println!("{:#?}", person);

    // You can still read single fields normally.
    println!("name = {}, age = {}", person.name, person.age);

    // Most built-in types already support Debug.
    let numbers = vec![1, 2, 3];
    println!("{:?}", numbers);
}
