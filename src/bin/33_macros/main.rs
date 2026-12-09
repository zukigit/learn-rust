use std::collections::HashMap;

// A macro is code that WRITES code. It runs at compile time.
// `macro_rules!` defines one. Each rule is: (pattern) => { code }.

// ---------- 1. No arguments ----------
macro_rules! say_hello {
    () => {
        println!("Hello from a macro!")
    };
}

// ---------- 2. One argument ----------
// `$x:expr` means "match any expression and call it $x".
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

// ---------- 3. Several rules (like match arms) ----------
// The first rule that matches is used.
macro_rules! describe {
    () => {
        "nothing"
    };
    ($x:expr) => {
        "one thing"
    };
    ($x:expr, $y:expr) => {
        "two things"
    };
}

// ---------- 4. Repetition ----------
// `$( ... ),*` means "zero or more, separated by commas".
// `$(,)?` allows an optional trailing comma.
// This is how `vec!` works.
macro_rules! my_vec {
    ( $( $x:expr ),* $(,)? ) => {{
        let mut v = Vec::new();
        $( v.push($x); )* // repeat this line once for each $x
        v
    }};
}

// Repetition with your own syntax: `key => value`.
macro_rules! hashmap {
    ( $( $key:expr => $value:expr ),* $(,)? ) => {{
        let mut map = HashMap::new();
        $( map.insert($key, $value); )*
        map
    }};
}

// ---------- 5. Recursion ----------
// `+` means "one or more". The macro calls itself with fewer arguments.
macro_rules! max {
    ($x:expr) => {
        $x
    };
    ($x:expr, $( $rest:expr ),+) => {{
        let a = $x;
        let b = max!($( $rest ),+);
        if a > b { a } else { b }
    }};
}

// ---------- 6. Making new items ----------
// `$name:ident` matches a NAME (identifier), so we can generate functions.
macro_rules! make_greeter {
    ($name:ident, $text:expr) => {
        fn $name() {
            println!("{}", $text);
        }
    };
}

make_greeter!(greet_english, "Hello!");
make_greeter!(greet_spanish, "¡Hola!");

// Generate a struct + a method. `$t:ty` matches a TYPE.
macro_rules! make_wrapper {
    ($name:ident, $t:ty) => {
        #[derive(Debug)]
        struct $name($t);

        impl $name {
            fn value(&self) -> $t {
                self.0
            }
        }
    };
}

make_wrapper!(Meters, f64);
make_wrapper!(Age, u8);

#[derive(Debug)]
enum Shape {
    Circle(f64),
    Square(f64),
}

fn main() {
    say_hello!();

    // A macro gets the expression as ONE unit, not as plain text.
    // So square!(2 + 3) is (2 + 3) * (2 + 3) = 25, not 2 + 3 * 2 + 3 = 11.
    println!("square!(4)     = {}", square!(4));
    println!("square!(2 + 3) = {}", square!(2 + 3));

    println!("describe!()     = {}", describe!());
    println!("describe!(1)    = {}", describe!(1));
    println!("describe!(1, 2) = {}", describe!(1, 2));

    let v = my_vec![10, 20, 30];
    println!("my_vec = {:?}", v);

    let ages = hashmap! {
        "Harry" => 17,
        "Ron" => 17,
        "Hagrid" => 63,
    };
    println!("Hagrid is {}", ages["Hagrid"]);

    println!("max = {}", max!(3, 9, 2, 7));

    greet_english();
    greet_spanish();

    let distance = Meters(12.5);
    let age = Age(20);
    println!("{:?} -> {}, {:?} -> {}", distance, distance.value(), age, age.value());

    // ---------- Useful built-in macros ----------

    // dbg! prints the file, line, expression and value (to stderr),
    // then RETURNS the value, so you can wrap any expression with it.
    let total = dbg!(2 * 21);
    println!("total = {}", total);

    // matches! -> true if the value fits the pattern.
    for shape in [Shape::Circle(1.0), Shape::Square(8.0)] {
        let is_circle = matches!(shape, Shape::Circle(_));
        let is_big = matches!(shape, Shape::Circle(r) | Shape::Square(r) if r > 5.0);
        println!("{:?}: circle? {}, big? {}", shape, is_circle, is_big);
    }

    // assert! / assert_eq! -> panic if the check fails. Used a lot in tests.
    assert!(total > 0, "total should be positive");
    assert_eq!(square!(3), 9);
    println!("all asserts passed");

    // unreachable! -> "this can never happen". Panics if it does.
    let n = 7;
    let parity = match n % 2 {
        0 => "even",
        1 => "odd",
        _ => unreachable!("n % 2 is always 0 or 1"),
    };
    println!("{} is {}", n, parity);

    // todo! -> "not written yet". Compiles, but panics when it runs.
    // let x: i32 = todo!(); // uncomment and run to see the panic

    // See the code a macro generates (needs the cargo-expand tool):
    //   cargo install cargo-expand
    //   cargo expand --bin 33_macros
}
