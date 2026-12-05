fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    // `.iter()` creates an iterator that goes through each item.
    for n in numbers.iter() {
        print!("{} ", n);
    }
    println!();

    // `map`: change each item. `collect`: turn the result into a Vec.
    let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
    println!("doubled = {:?}", doubled);

    // `filter`: keep only items that match.
    let evens: Vec<i32> = numbers.iter().filter(|x| *x % 2 == 0).cloned().collect();
    println!("evens   = {:?}", evens);

    // Chain several steps together.
    let result: Vec<i32> = numbers
        .iter()
        .filter(|x| *x % 2 == 1) // keep odd: 1, 3, 5
        .map(|x| x * 10)         // times 10: 10, 30, 50
        .collect();
    println!("odd x10 = {:?}", result);

    // `sum`, `count`, `max`, `min`.
    let total: i32 = numbers.iter().sum();
    println!("sum   = {}", total);
    println!("count = {}", numbers.iter().count());
    println!("max   = {:?}", numbers.iter().max());
    println!("min   = {:?}", numbers.iter().min());

    // `find`: first item that matches (returns Option).
    let first_big = numbers.iter().find(|x| **x > 3);
    println!("first > 3 = {:?}", first_big);

    // `any` / `all`: check conditions.
    println!("any > 5? {}", numbers.iter().any(|x| *x > 5));
    println!("all > 0? {}", numbers.iter().all(|x| *x > 0));

    // `enumerate`: get the index too.
    for (i, n) in numbers.iter().enumerate() {
        println!("index {} = {}", i, n);
    }
}
