// A trait describes behavior that types can share.
trait Speak {
    // Every type that implements Speak must write this method.
    fn name(&self) -> String;

    // A default method: types get this for free (and can override it).
    fn speak(&self) -> String {
        format!("{} makes a sound", self.name())
    }
}

struct Dog;
struct Cat;
struct Fish;

impl Speak for Dog {
    fn name(&self) -> String {
        String::from("Dog")
    }
    // Override the default.
    fn speak(&self) -> String {
        String::from("Dog says: Woof!")
    }
}

impl Speak for Cat {
    fn name(&self) -> String {
        String::from("Cat")
    }
    fn speak(&self) -> String {
        String::from("Cat says: Meow!")
    }
}

impl Speak for Fish {
    fn name(&self) -> String {
        String::from("Fish")
    }
    // Uses the default `speak`.
}

// Accept ANY type that implements Speak.
fn introduce(animal: &impl Speak) {
    println!("{}", animal.speak());
}

fn main() {
    introduce(&Dog);
    introduce(&Cat);
    introduce(&Fish);

    // A list of different types that all implement Speak.
    // `Box<dyn Speak>` means "some type that implements Speak".
    let animals: Vec<Box<dyn Speak>> = vec![Box::new(Dog), Box::new(Cat), Box::new(Fish)];
    for a in &animals {
        println!("- {}", a.name());
    }
}
