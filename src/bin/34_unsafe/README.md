# 34 - Unsafe

How to do things the compiler can't check, and how to keep them safe.

## Key ideas

- `unsafe { ... }` does **not** turn off Rust's checks. The borrow checker,
  type checker and bounds checks still work.
- It only unlocks **5 extra abilities**:

| # | Ability | Why the compiler can't check it |
|---|---------|---------------------------------|
| 1 | dereference a raw pointer (`*ptr`) | the pointer may be null or point to freed memory |
| 2 | call an `unsafe fn` (including C functions) | the function has rules the caller must follow |
| 3 | read or write a `static mut` | another thread may use it at the same time |
| 4 | implement an `unsafe trait` | the trait has rules the implementer must follow |
| 5 | read a `union` field | Rust doesn't know which field holds real data |

- Inside `unsafe`, **you** promise the code is correct. If you're wrong, you
  get **undefined behavior**: crashes, wrong results, or security bugs.
- Always add a `// SAFETY:` comment saying why the code is correct.
- For an `unsafe fn` or `unsafe trait`, write a `# Safety` doc section
  listing the rules.

## Raw pointers

| Type | Like | Notes |
|------|------|-------|
| `*const T` | `&T` | read-only |
| `*mut T` | `&mut T` | writable |

Unlike references, raw pointers can be null, can dangle, and can break the
borrowing rules. **Creating** one is safe; **using** one is unsafe.

```rust
let mut n = 5;
let p = &raw mut n;      // safe
unsafe { *p += 1; }      // unsafe: we promise `p` is valid
```

## The main pattern: a safe wrapper

Keep the `unsafe` part tiny, check everything first, and expose a **safe**
function. Callers never write `unsafe`.

```rust
fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len);              // this check makes it safe
    let ptr = values.as_mut_ptr();
    // SAFETY: mid <= len, so the two halves don't overlap.
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}
```

Much of the standard library (`Vec`, `String`, `split_at_mut`) works this way.

## Calling C code (FFI)

```rust
unsafe extern "C" {
    fn abs(input: i32) -> i32;
}

let n = unsafe { abs(-3) };
```

In Rust 2024 the block itself must be `unsafe extern`. If a C function is
always safe to call, you can mark it `safe fn abs(input: i32) -> i32;` and
then call it without `unsafe`.

## Rust 2024 changes

- Inside an `unsafe fn`, unsafe actions still need their own `unsafe { }` block.
- You can't take a reference (`&`) to a `static mut`, so you can't pass it to
  `println!`. Copy the value out first, or better, use an atomic or a `Mutex`.

## When to use `unsafe`

Almost never in normal code. Try these first:

| Instead of | Use |
|------------|-----|
| `static mut` | `AtomicU32`, `Mutex`, `OnceLock` |
| raw pointers to share data | `Rc`, `Arc`, `RefCell` (lesson 26) |
| `union` for bit tricks | `f32::to_bits`, `from_le_bytes` |
| `mem::transmute` | `From` / `TryFrom`, `as` |

You need it mostly for calling C libraries, talking to hardware, or writing
low-level data structures.

## Run it

```bash
cargo run --bin 34_unsafe
```

To catch undefined behavior in unsafe code, try
[Miri](https://github.com/rust-lang/miri) (needs the nightly toolchain):

```bash
rustup +nightly component add miri
cargo +nightly miri run --bin 34_unsafe
```

## Try it yourself

- Remove the `unsafe { }` around `*r2 += 1` and read the error.
- Call `split_at_mut(&mut values, 10)` and see the `assert!` stop it.
- Write `read_at(data.as_ptr(), 5)` and think about why it's undefined behavior.
- Add `unsafe impl Zeroable for i64 {}` and use `zeroed::<i64>()`.
