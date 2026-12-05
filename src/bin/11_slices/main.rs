fn main() {
    // A string slice `&str` is a reference to part of a String.
    let text = String::from("hello world");

    let hello = &text[0..5];  // index 0 to 4
    let world = &text[6..11]; // index 6 to 10
    println!("{} | {}", hello, world);

    // Shortcuts.
    let start = &text[..5]; // from the beginning
    let end = &text[6..];   // to the end
    let all = &text[..];    // the whole string
    println!("{} | {} | {}", start, end, all);

    // String literals are already slices (&str).
    let literal: &str = "I am a slice";
    println!("{}", literal);

    println!("first word: {}", first_word(&text));
    println!("first word: {}", first_word("rust is fun"));

    // Array slices work the same way.
    let numbers = [1, 2, 3, 4, 5];
    let middle: &[i32] = &numbers[1..4];
    println!("middle: {:?}", middle); // [2, 3, 4]
}

// Taking `&str` works for both String (with &) and string literals.
fn first_word(s: &str) -> &str {
    for (i, ch) in s.chars().enumerate() {
        if ch == ' ' {
            return &s[..i];
        }
    }
    s
}
