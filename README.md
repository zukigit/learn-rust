# Learn Rust

A simple, step-by-step project for learning the basics of Rust.

Each lesson is one folder with:

- `main.rs` - a small program you can run
- `README.md` - a short explanation of the topic

## How to run a lesson

```bash
cargo run --bin 01_hello_world
```

Change the name to run another lesson, for example `cargo run --bin 09_ownership`.

## Lessons

Follow them in order. Each lesson builds on the ones before it.

✅ = studied

### Part 1 - Getting started

| #  | Lesson                                                  | Topic                          |
|----|---------------------------------------------------------|--------------------------------|
| 01 | [Hello World](src/bin/01_hello_world/README.md) ✅         | `main`, `println!`             |
| 02 | [Formatting](src/bin/02_formatting/README.md) ✅           | `{}`, width, alignment         |
| 03 | [Debug](src/bin/03_debug/README.md) ✅                     | `{:?}`, `#[derive(Debug)]`     |
| 04 | [Display](src/bin/04_display/README.md) ✅                 | `impl fmt::Display`            |

### Part 2 - Basics

| #  | Lesson                                                  | Topic                          |
|----|---------------------------------------------------------|--------------------------------|
| 05 | [Variables](src/bin/05_variables/README.md) ✅             | `let`, `mut`, `const`, shadowing |
| 06 | [Data Types](src/bin/06_data_types/README.md) ✅           | integers, floats, tuples, arrays |
| 07 | [Functions](src/bin/07_functions/README.md) ✅             | parameters, return values      |
| 08 | [Control Flow](src/bin/08_control_flow/README.md) ✅       | `if`, `loop`, `while`, `for`   |

### Part 3 - Ownership

| #  | Lesson                                                  | Topic                          |
|----|---------------------------------------------------------|--------------------------------|
| 09 | [Ownership](src/bin/09_ownership/README.md) ✅             | move, copy, clone, drop        |
| 10 | [References](src/bin/10_references/README.md) ✅           | `&`, `&mut`, borrowing rules   |
| 11 | [Slices](src/bin/11_slices/README.md) ✅                   | `&str`, `&[T]`                 |

### Part 4 - Custom types

| #  | Lesson                                                  | Topic                          |
|----|---------------------------------------------------------|--------------------------------|
| 12 | [Structs](src/bin/12_structs/README.md) ✅                 | `struct`, `impl`, methods      |
| 13 | [Enums](src/bin/13_enums/README.md) ✅                     | `enum`, variants with data     |
| 14 | [Pattern Matching](src/bin/14_pattern_matching/README.md) ✅ | `match`, `if let`            |
| 15 | [Option](src/bin/15_option/README.md) ✅                   | `Some`, `None`                 |
| 16 | [Error Handling](src/bin/16_error_handling/README.md) ✅   | `Result`, `?`, `panic!`        |

### Part 5 - Collections

| #  | Lesson                                                  | Topic                          |
|----|---------------------------------------------------------|--------------------------------|
| 17 | [Vectors](src/bin/17_vectors/README.md) ✅                 | `Vec<T>`                       |
| 18 | [Strings](src/bin/18_strings/README.md) ✅                 | `String` vs `&str`             |
| 19 | [HashMaps](src/bin/19_hashmaps/README.md) ✅               | `HashMap<K, V>`                |

### Part 6 - Going further

| #  | Lesson                                                  | Topic                          |
|----|---------------------------------------------------------|--------------------------------|
| 20 | [Traits](src/bin/20_traits/README.md) ✅                   | shared behavior                |
| 21 | [Generics](src/bin/21_generics/README.md) ✅               | `<T>`, trait bounds            |
| 22 | [Closures](src/bin/22_closures/README.md) ✅               | `\|x\| x + 1`, `move`          |
| 23 | [Iterators](src/bin/23_iterators/README.md) ✅             | `map`, `filter`, `collect`     |
| 24 | [Modules](src/bin/24_modules/README.md) ✅                 | `mod`, `pub`, `use`            |

### Part 7 - Advanced

| #  | Lesson                                                  | Topic                          |
|----|---------------------------------------------------------|--------------------------------|
| 25 | [Lifetimes](src/bin/25_lifetimes/README.md) ✅             | `'a`, `'static`                |
| 26 | [Smart Pointers](src/bin/26_smart_pointers/README.md) ✅   | `Box`, `Rc`, `RefCell`, `dyn Trait` |
| 27 | [Custom Errors](src/bin/27_custom_errors/README.md) ✅     | error enums, `From`, `thiserror`, `anyhow` |
| 28 | [Shared State](src/bin/28_shared_state/README.md) ✅       | threads, `Arc<Mutex<T>>`, channels |
| 29 | [Stdin and Stdout](src/bin/29_stdin_stdout/README.md) ✅   | reading lines, stderr logs     |
| 30 | [Serde and JSON](src/bin/30_serde_json/README.md) ✅       | crates, `serde`, `serde_json`  |
| 31 | [Async with Tokio](src/bin/31_async_tokio/README.md) ✅    | `async`, `.await`, `tokio::spawn` |
| 32 | [JSON-RPC](src/bin/32_json_rpc/README.md) ✅             | requests, responses, notifications |
| 33 | [Macros](src/bin/33_macros/README.md) ✅                 | `macro_rules!`, derive, built-ins |
| 34 | [Unsafe](src/bin/34_unsafe/README.md) ✅                 | raw pointers, FFI, `static mut`, safe wrappers |

## Tips

- Read the lesson's `README.md` first, then read and run `main.rs`.
- Do the **"Try it yourself"** exercises at the end of each README.
- Read compiler errors carefully. The Rust compiler is very helpful!
- The official book is a great next step: https://doc.rust-lang.org/book/
