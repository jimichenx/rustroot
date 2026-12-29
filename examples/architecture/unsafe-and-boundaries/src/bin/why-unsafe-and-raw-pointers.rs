// Expect: E0133 (when uncommenting dereferencing raw pointers outside an unsafe block)

// ANCHOR: unsafe_fn_demo
unsafe fn write_hardware_register(reg_ptr: *mut u32, mask: u32) {
    // SAFETY: caller guarantees `reg_ptr` is non-null, aligned, and points to a valid u32.
    unsafe {
        *reg_ptr |= mask;
    }
}
// ANCHOR_END: unsafe_fn_demo

fn main() {
    // ANCHOR: create_raw_pointers
    let mut counter: i32 = 10;

    let r1: *const i32 = &raw const counter;
    let r2: *mut i32 = &raw mut counter;

    println!("[safe] created raw pointers: r1 = {r1:p}, r2 = {r2:p}");
    // ANCHOR_END: create_raw_pointers

    // println!("val = {}", *r1); // E0133: dereference of raw pointer is unsafe

    // ANCHOR: deref_in_unsafe
    // SAFETY: `r1` and `r2` point to the live, aligned stack variable `counter` with no data race.
    unsafe {
        *r2 += 5;
        println!("[unsafe deref] after *r2 += 5, *r1 = {}", *r1);
    }
    // ANCHOR_END: deref_in_unsafe

    let mut simulated_reg: u32 = 0b0001;
    let reg_addr: *mut u32 = &raw mut simulated_reg;
    // SAFETY: `reg_addr` points to a valid initialized stack `u32`.
    unsafe {
        write_hardware_register(reg_addr, 0b0100);
    }
    println!("[unsafe fn] register = {simulated_reg:#06b}");

    /*
    unsafe {
        let mut s = String::from("rust");
        let ref1 = &s;
        let ref2 = &mut s; // E0502: borrow checker stays active inside unsafe
        println!("{ref1}, {ref2}");
    }
    */
}
