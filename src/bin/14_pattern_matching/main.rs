enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u32 {
    // `match` checks each pattern from top to bottom.
    // It must cover EVERY possible variant.
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}

enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
}

fn area(shape: Shape) -> f64 {
    // Patterns can pull data out of variants.
    match shape {
        Shape::Circle(r) => 3.14 * r * r,
        Shape::Rectangle(w, h) => w * h,
    }
}

fn main() {
    println!("dime = {} cents", value_in_cents(Coin::Dime));
    println!("quarter = {} cents", value_in_cents(Coin::Quarter));
    println!("penny + nickel = {}", value_in_cents(Coin::Penny) + value_in_cents(Coin::Nickel));

    println!("circle area = {}", area(Shape::Circle(2.0)));
    println!("rect area   = {}", area(Shape::Rectangle(3.0, 4.0)));

    // Match on numbers. `_` matches anything else.
    let number = 7;
    match number {
        1 => println!("one"),
        2 | 3 => println!("two or three"),     // `|` means OR
        4..=9 => println!("between 4 and 9"),  // range
        _ => println!("something else"),       // everything else
    }

    // `if let` is a short way to match just ONE pattern.
    let shape = Shape::Circle(1.0);
    if let Shape::Circle(r) = shape {
        println!("it is a circle with radius {}", r);
    } else {
        println!("not a circle");
    }
}
