# 08 - Control Flow

How to make decisions and repeat code.

## Key ideas

| Keyword    | What it does                                |
|------------|---------------------------------------------|
| `if/else`  | run code only when a condition is true      |
| `loop`     | repeat forever until `break`                |
| `while`    | repeat while a condition is true            |
| `for`      | go through each item in a range or list     |
| `break`    | stop the loop (can also return a value)     |
| `continue` | skip to the next round of the loop          |

- The condition in `if` must be a `bool`. `if 1 { }` is an error.
- `if` is an expression: `let kind = if x > 0 { "pos" } else { "neg" };`
- `1..4` is 1, 2, 3. `1..=4` is 1, 2, 3, 4.

## Example

```rust
for i in 1..=3 {
    if i % 2 == 0 {
        println!("{} is even", i);
    } else {
        println!("{} is odd", i);
    }
}
```

## Run it

```bash
cargo run --bin 08_control_flow
```

## Try it yourself

- Print numbers 1 to 15. Print "Fizz" for multiples of 3, "Buzz" for multiples
  of 5, and "FizzBuzz" for both.
