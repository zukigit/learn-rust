fn main() {
    // ----- if / else if / else -----
    let number = 7;
    if number < 5 {
        println!("small");
    } else if number < 10 {
        println!("medium");
    } else {
        println!("big");
    }

    // `if` is an expression, so it can give a value.
    let kind = if number % 2 == 0 { "even" } else { "odd" };
    println!("{} is {}", number, kind);

    // ----- loop: repeats forever until `break` -----
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 3 {
            break counter * 10; // `break` can return a value
        }
    };
    println!("loop result = {}", result);

    // ----- while: repeats while a condition is true -----
    let mut n = 3;
    while n > 0 {
        println!("{}...", n);
        n -= 1;
    }
    println!("Go!");

    // ----- for: go through a range or a collection -----
    for i in 1..4 {
        // 1..4 means 1, 2, 3 (4 is NOT included)
        println!("i = {}", i);
    }

    for i in 1..=3 {
        // 1..=3 means 1, 2, 3 (3 IS included)
        println!("inclusive i = {}", i);
    }

    let fruits = ["apple", "banana", "cherry"];
    for fruit in fruits {
        println!("I like {}", fruit);
    }

    // `continue` skips to the next round.
    for i in 1..=5 {
        if i == 3 {
            continue;
        }
        println!("not three: {}", i);
    }
}
