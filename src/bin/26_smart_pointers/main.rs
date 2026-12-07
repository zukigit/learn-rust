use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ---------- Box<T> ----------
// Box puts a value on the heap. Two common uses:
// 1. A recursive type (its size would be infinite otherwise).
#[derive(Debug)]
#[allow(dead_code)] // fields are only read by Debug
enum List {
    Item(i32, Box<List>),
    End,
}

// 2. Trait objects: store DIFFERENT types behind one trait.
trait Tool {
    fn name(&self) -> &str;
    fn run(&self, input: i64) -> i64;
}

struct Double;
struct Square;

impl Tool for Double {
    fn name(&self) -> &str { "double" }
    fn run(&self, input: i64) -> i64 { input * 2 }
}

impl Tool for Square {
    fn name(&self) -> &str { "square" }
    fn run(&self, input: i64) -> i64 { input * input }
}

fn main() {
    let list = List::Item(1, Box::new(List::Item(2, Box::new(List::End))));
    println!("list = {:?}", list);

    // A tool registry: name -> boxed tool.
    let mut tools: HashMap<String, Box<dyn Tool>> = HashMap::new();
    for tool in [Box::new(Double) as Box<dyn Tool>, Box::new(Square)] {
        tools.insert(tool.name().to_string(), tool);
    }

    for name in ["double", "square", "unknown"] {
        match tools.get(name) {
            Some(tool) => println!("{}(7) = {}", name, tool.run(7)),
            None => println!("no tool called '{}'", name),
        }
    }

    // ---------- Rc<T> ----------
    // Rc = "reference counted". Many owners of the same value (single thread).
    let config = Rc::new(String::from("debug=true"));
    let a = Rc::clone(&config); // cheap: just +1 to the counter
    let b = Rc::clone(&config);
    println!("config = {}, owners = {}", a, Rc::strong_count(&config));
    drop(b);
    println!("after drop, owners = {}", Rc::strong_count(&config));

    // ---------- RefCell<T> ----------
    // RefCell lets you mutate through a shared reference.
    // The borrow rules are checked at RUNTIME instead of compile time.
    let counter = Rc::new(RefCell::new(0));
    let c1 = Rc::clone(&counter);
    let c2 = Rc::clone(&counter);
    *c1.borrow_mut() += 1;
    *c2.borrow_mut() += 10;
    println!("counter = {}", counter.borrow());

    // Rc<RefCell<T>> = shared + mutable, single thread.
    // For multiple threads you use Arc<Mutex<T>> instead (next lessons).
}
