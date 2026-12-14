use std::slice;

static HELLO_WORLD: &str = "Hello, world";
static mut COUNTER: u32 = 0;

/// SAFETY: Calling this from more than a single thread at a time is undefined
/// behaviour, so you *must* guarantee you only call it from a single thread at a time.
unsafe fn add_to_count(inc: u32) {
    unsafe {
        COUNTER += inc;
    }
}

fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let ptr = values.as_mut_ptr();

    assert!(mid <= len);

    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut num = 5;

    let r1 = &raw const num;
    let r2 = &raw mut num;

    unsafe {
        println!("r1 is: {}", *r1);
        println!("r2 is: {}", *r2);
    }

    // Accessin or Modifying a mutable Static Variable.
    // ------------------------------------------------
    println!("Value is: {HELLO_WORLD}");

    unsafe {
        // SAFETY: This is only called in a single thread in 'main'
        add_to_count(3);
        println!("COUNTER: {}", *(&raw const COUNTER));
    }
}
