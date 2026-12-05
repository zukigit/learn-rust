use std::fmt;

struct Person {
    name: String,
    age: u8,
}

// Implement `Display` so we can print `Person` with `{}`.
impl fmt::Display for Person {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} is {} years old", self.name, self.age)
    }
}

fn main() {
    let person = Person {
        name: String::from("Harry"),
        age: 20,
    };

    // This works only because we implemented Display above.
    println!("{}", person);
}
