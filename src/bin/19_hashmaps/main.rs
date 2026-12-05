use std::collections::HashMap;

fn main() {
    // A HashMap stores key -> value pairs.
    let mut scores: HashMap<String, u32> = HashMap::new();

    // Insert.
    scores.insert(String::from("Alice"), 90);
    scores.insert(String::from("Bob"), 75);
    println!("scores = {:?}", scores);

    // Get a value (returns Option).
    match scores.get("Alice") {
        Some(score) => println!("Alice: {}", score),
        None => println!("Alice not found"),
    }

    // Insert with the same key replaces the old value.
    scores.insert(String::from("Bob"), 80);
    println!("Bob updated: {:?}", scores.get("Bob"));

    // Insert only if the key does not exist yet.
    scores.entry(String::from("Carol")).or_insert(60);
    scores.entry(String::from("Alice")).or_insert(0); // Alice stays 90

    // Check and remove.
    println!("has Bob? {}", scores.contains_key("Bob"));
    scores.remove("Bob");

    // Loop over all pairs (order is NOT guaranteed).
    for (name, score) in &scores {
        println!("{} -> {}", name, score);
    }

    // Example: count words.
    let text = "the cat and the dog and the bird";
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let count = counts.entry(word).or_insert(0);
        *count += 1;
    }
    println!("word counts = {:?}", counts);
}
