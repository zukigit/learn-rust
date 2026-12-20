use std::slice;
use std::sync::atomic::{AtomicU32, Ordering};

// `unsafe` does NOT turn off the borrow checker or other checks.
// It unlocks 5 extra "superpowers" that the compiler cannot check for you:
//   1. dereference a raw pointer
//   2. call an `unsafe fn`
//   3. read or write a `static mut`
//   4. implement an `unsafe trait`
//   5. read a field of a `union`
// Inside `unsafe { }` YOU promise the code is correct.
// Write a `// SAFETY:` comment explaining why.

// ---------- 2. unsafe fn ----------
// An `unsafe fn` has rules the CALLER must follow.
// Write them in a `# Safety` doc section.

/// Returns the value `index` places after `ptr`.
///
/// # Safety
/// `ptr` must point to a valid `i32` array with more than `index` items.
unsafe fn read_at(ptr: *const i32, index: usize) -> i32 {
    // SAFETY: the caller promised `ptr + index` is inside the array.
    unsafe { *ptr.add(index) }
}

// ---------- Safe wrapper around unsafe code ----------
// This is the most important pattern. The unsafe part is small and hidden
// inside a SAFE function that checks everything first.
// The standard library's `slice::split_at_mut` works like this.
fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len, "mid is out of range"); // the check that makes it safe
    let ptr = values.as_mut_ptr();

    // The borrow checker can't see that the two halves don't overlap,
    // so `(&mut values[..mid], &mut values[mid..])` won't compile.
    // SAFETY: mid <= len, so both halves are inside `values` and don't overlap.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

// ---------- 2b. Calling C code (FFI) ----------
// Functions from another language can't be checked by Rust,
// so the whole block is `unsafe extern`.
unsafe extern "C" {
    // `abs` from the C standard library.
    fn abs(input: i32) -> i32;
}

// ---------- 3. static mut ----------
// A global variable you can change. Any thread could touch it at the same
// time, so every access is unsafe.
static mut UNSAFE_COUNTER: u32 = 0;

fn increment_unsafe() {
    // SAFETY: this program only touches UNSAFE_COUNTER from one thread.
    unsafe {
        UNSAFE_COUNTER += 1;
    }
}

// The safe alternative: an atomic. No `unsafe` needed. Prefer this.
static SAFE_COUNTER: AtomicU32 = AtomicU32::new(0);

// ---------- 4. unsafe trait ----------
// An `unsafe trait` has rules the IMPLEMENTER must follow.
// `Send` and `Sync` (lesson 28) are unsafe traits.

/// # Safety
/// Only implement this for types where "all bytes are zero" is a valid value.
unsafe trait Zeroable {}

// SAFETY: 0 is a valid u32, and 0.0 is a valid f64.
unsafe impl Zeroable for u32 {}
unsafe impl Zeroable for f64 {}
// NOT for `&i32` or `Box<T>`: a zero pointer is invalid for them.

// A safe function, thanks to the trait's promise.
fn zeroed<T: Zeroable>() -> T {
    // SAFETY: `T: Zeroable` promises all-zero bytes are a valid T.
    unsafe { std::mem::zeroed() }
}

// ---------- 5. union ----------
// Like a struct, but all fields share the SAME memory.
// Rust doesn't know which field is "active", so reading one is unsafe.
#[repr(C)]
union IntOrFloat {
    i: u32,
    f: f32,
}

fn main() {
    // ---------- 1. Raw pointers ----------
    // `*const T` (read-only) and `*mut T` (writable).
    // Making one is SAFE. Using one (`*ptr`) is unsafe,
    // because the pointer could be null or point to freed memory.
    let mut number = 5;
    let r1 = &raw const number;
    let r2 = &raw mut number;
    println!("pointer address = {:?}", r1);

    // SAFETY: both point to `number`, which is still alive.
    unsafe {
        *r2 += 1;
        println!("*r1 = {}", *r1);
    }

    // A pointer to a random address. Making it is fine,
    // reading it would crash (or worse).
    let _danger = 0x12345 as *const i32;
    // unsafe { println!("{}", *_danger); } // undefined behavior!

    // ---------- 2. Calling an unsafe fn ----------
    let data = [10, 20, 30];
    // SAFETY: `data` has 3 items, so index 2 is valid.
    let third = unsafe { read_at(data.as_ptr(), 2) };
    println!("third = {}", third);

    // The safe wrapper: callers never write `unsafe`.
    let mut values = [1, 2, 3, 4, 5];
    let (left, right) = split_at_mut(&mut values, 2);
    left[0] = 100;
    right[0] = 300;
    println!("left = {:?}, right = {:?}", left, right);

    // SAFETY: C's `abs` is fine for any i32 except i32::MIN.
    let positive = unsafe { abs(-42) };
    println!("abs(-42) from C = {}", positive);

    // ---------- 3. static mut vs atomic ----------
    for _ in 0..3 {
        increment_unsafe();
        SAFE_COUNTER.fetch_add(1, Ordering::SeqCst);
    }
    // Copy the value out first. Taking a reference to a `static mut`
    // (which println! would do) is not allowed in Rust 2024.
    // SAFETY: single thread, nobody is writing right now.
    let unsafe_count = unsafe { UNSAFE_COUNTER };
    println!("static mut counter = {}", unsafe_count);
    println!("atomic counter     = {}", SAFE_COUNTER.load(Ordering::SeqCst));

    // ---------- 4. unsafe trait ----------
    let a: u32 = zeroed();
    let b: f64 = zeroed();
    println!("zeroed u32 = {}, zeroed f64 = {}", a, b);

    // ---------- 5. union ----------
    let value = IntOrFloat { f: 1.0 };
    // SAFETY: every bit pattern is a valid u32.
    let bits = unsafe { value.i };
    println!("1.0 as bits = {:#x}", bits);
    // The safe way to do the same thing:
    println!("1.0.to_bits = {:#x}", 1.0_f32.to_bits());
}
