fn main() {
    // Two main string types:
    //   &str   -> borrowed, fixed text (e.g. "hello")
    //   String -> owned, can grow and change
    let slice: &str = "hello";
    let mut owned: String = String::from("hello");

    // Convert &str -> String.
    let s1 = slice.to_string();
    let s2 = String::from(slice);
    println!("{} {}", s1, s2);

    // Add text to a String.
    owned.push_str(", world");
    owned.push('!');
    println!("{}", owned);

    // Join strings with `+` (left side must be a String).
    let first = String::from("Hello");
    let second = String::from("Rust");
    let joined = first + " " + &second; // `first` is moved here
    println!("{}", joined);

    // `format!` is easier and moves nothing.
    let a = "tic";
    let b = "tac";
    let game = format!("{}-{}-toe", a, b);
    println!("{}", game);

    // Useful methods.
    let text = "  Learn Rust Today  ";
    println!("len       = {}", text.len());
    println!("trim      = '{}'", text.trim());
    println!("upper     = {}", text.to_uppercase());
    println!("lower     = {}", text.to_lowercase());
    println!("contains  = {}", text.contains("Rust"));
    println!("replace   = {}", text.replace("Today", "Now"));

    // Split into words.
    for word in text.split_whitespace() {
        println!("word: {}", word);
    }

    // Loop over characters.
    for c in "abc".chars() {
        println!("char: {}", c);
    }
}
