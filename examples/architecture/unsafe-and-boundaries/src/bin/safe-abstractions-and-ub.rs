// Expect: E0499 (when uncommenting naive_split_at_mut)
use std::mem::MaybeUninit;
use std::slice;

/*
fn naive_split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len);
    (&mut values[..mid], &mut values[mid..]) // E0499
}
*/

// ANCHOR: safe_split_at_mut
pub fn my_split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let ptr: *mut i32 = values.as_mut_ptr();

    assert!(mid <= len, "mid ({mid}) out of bounds for len ({len})");

    // SAFETY: `assert!(mid <= len)` ensures `[ptr, ptr + mid)` and `[ptr + mid, ptr + len)`
    // are valid, in-bounds, and non-overlapping sub-slices tied to `values`'s lifetime.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}
// ANCHOR_END: safe_split_at_mut

// ANCHOR: mod_trust_boundary
pub mod trusted_buffer {
    pub struct FixedPair {
        data: [i32; 2],
        active_len: usize,
    }

    impl FixedPair {
        pub fn new(first: i32) -> Self {
            Self {
                data: [first, 0],
                active_len: 1,
            }
        }

        pub fn push_second(&mut self, second: i32) {
            self.data[1] = second;
            self.active_len = 2;
        }

        pub fn last_valid(&self) -> i32 {
            // SAFETY: all methods in this module maintain `1 <= active_len <= 2`.
            unsafe { *self.data.get_unchecked(self.active_len - 1) }
        }
    }
}
// ANCHOR_END: mod_trust_boundary

// ANCHOR: maybe_uninit_slot
fn init_string_slot() -> String {
    let mut slot: MaybeUninit<String> = MaybeUninit::uninit();
    slot.write(String::from("initialized-in-place"));
    // SAFETY: `slot.write(...)` just initialized a valid `String`.
    unsafe { slot.assume_init() }
}
// ANCHOR_END: maybe_uninit_slot

fn main() {
    let mut scores = [10, 20, 30, 40, 50, 60];

    let (left, right) = my_split_at_mut(&mut scores, 2);
    left[0] += 5;
    right[3] += 100;
    println!("[my_split_at_mut] scores = {scores:?}");

    let mut pair = trusted_buffer::FixedPair::new(42);
    println!("[FixedPair] initial last = {}", pair.last_valid());
    pair.push_second(99);
    println!("[FixedPair] after push last = {}", pair.last_valid());

    println!("[MaybeUninit] value = {:?}", init_string_slot());
}
