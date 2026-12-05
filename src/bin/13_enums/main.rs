// An enum is a type that can be ONE of several variants.
#[derive(Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

// Variants can hold data.
// (`allow(dead_code)` hides a warning: we only print the data here.
//  You will learn how to read it with `match` in the next lesson.)
#[allow(dead_code)]
#[derive(Debug)]
enum Message {
    Quit,                       // no data
    Move { x: i32, y: i32 },    // named fields, like a struct
    Write(String),              // one value
    ChangeColor(u8, u8, u8),    // several values
}

// Enums can have methods too.
impl Message {
    fn describe(&self) {
        println!("message: {:?}", self);
    }
}

fn main() {
    let dir = Direction::Up;
    println!("direction = {:?}", dir);

    let all = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];
    println!("all directions = {:?}", all);

    let messages = [
        Message::Quit,
        Message::Move { x: 10, y: 20 },
        Message::Write(String::from("hello")),
        Message::ChangeColor(255, 0, 0),
    ];

    for m in &messages {
        m.describe();
    }
}
