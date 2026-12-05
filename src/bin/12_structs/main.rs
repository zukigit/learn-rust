// A struct groups related values together.
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

// `impl` adds methods and functions to the struct.
impl Rectangle {
    // Associated function (no `self`). Often used as a constructor.
    // Called with `Rectangle::new(...)`.
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    // Associated function that makes a square.
    fn square(size: u32) -> Rectangle {
        Rectangle { width: size, height: size }
    }

    // Method: takes `&self`, called with `rect.area()`.
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // Method that changes the struct: takes `&mut self`.
    fn double(&mut self) {
        self.width *= 2;
        self.height *= 2;
    }
}

// A tuple struct: fields have no names.
struct Color(u8, u8, u8);

fn main() {
    // Create a struct directly.
    let rect1 = Rectangle { width: 30, height: 50 };
    println!("rect1 = {:?}", rect1);
    println!("width = {}", rect1.width);
    println!("area  = {}", rect1.area());

    // Create using an associated function.
    let mut rect2 = Rectangle::new(10, 20);
    rect2.double();
    println!("rect2 after double = {:?}", rect2);

    let sq = Rectangle::square(5);
    println!("square area = {}", sq.area());

    // Tuple struct.
    let red = Color(255, 0, 0);
    println!("red = ({}, {}, {})", red.0, red.1, red.2);
}
