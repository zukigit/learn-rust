fn main() {
    // `{}` is a placeholder. It is replaced by the value after the text.
    println!("{} days", 31);

    // Positional arguments: {0} is the first value, {1} is the second.
    println!("{0}, this is {1}. {1}, this is {0}", "Alice", "Bob");

    // Named arguments.
    println!("{subject} {verb} {object}",
             subject = "the quick brown fox",
             verb = "jumps over",
             object = "the lazy dog");

    // Use a variable name directly inside `{}`.
    let city = "Yangon";
    println!("I live in {city}");

    // Number formats.
    println!("Decimal: {}",   255); // 255
    println!("Binary:  {:b}", 255); // 11111111
    println!("Octal:   {:o}", 255); // 377
    println!("Hex:     {:x}", 255); // ff

    // Width and alignment.
    println!("[{:>5}]", 1);  // right align -> [    1]
    println!("[{:<5}]", 1);  // left align  -> [1    ]
    println!("[{:^5}]", 1);  // center      -> [  1  ]
    println!("[{:0>5}]", 1); // pad with 0  -> [00001]

    // Decimal places.
    let pi = 3.14159;
    println!("Pi is about {:.2}", pi); // 3.14
}
