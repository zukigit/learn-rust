use std::fmt::Display;

// A generic function: `T` can be any type.
// `T: PartialOrd + Copy` means T must be comparable and copyable.
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut biggest = list[0];
    for &item in list {
        if item > biggest {
            biggest = item;
        }
    }
    biggest
}

// A generic struct.
struct Point<T> {
    x: T,
    y: T,
}

impl<T: Display> Point<T> {
    fn show(&self) {
        println!("Point({}, {})", self.x, self.y);
    }
}

// A generic struct with two different types.
#[derive(Debug)]
struct Pair<A, B> {
    first: A,
    second: B,
}

fn main() {
    // Same function works for different types.
    println!("largest i32  = {}", largest(&[3, 7, 2, 9, 4]));
    println!("largest f64  = {}", largest(&[1.5, 0.2, 8.8]));
    println!("largest char = {}", largest(&['a', 'z', 'm']));

    let p1 = Point { x: 5, y: 10 };
    let p2 = Point { x: 1.5, y: 2.5 };
    p1.show();
    p2.show();

    let pair = Pair { first: "age", second: 20 };
    println!("{:?}", pair);
    println!("{} = {}", pair.first, pair.second);
}
