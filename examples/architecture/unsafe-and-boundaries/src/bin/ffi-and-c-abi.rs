use std::ffi::{CStr, CString, c_char, c_int};
use std::mem::{offset_of, size_of};
use std::panic::catch_unwind;

// ANCHOR: rust_calls_c
unsafe extern "C" {
    fn abs(input: c_int) -> c_int;
    fn strlen(s: *const c_char) -> usize;
}

pub fn safe_c_abs(n: i32) -> Option<i32> {
    if n == i32::MIN {
        return None;
    }
    // SAFETY: `i32::MIN` is excluded, so C `abs` cannot overflow.
    Some(unsafe { abs(n) })
}
// ANCHOR_END: rust_calls_c

// ANCHOR: repr_c_layout
struct DefaultRustPacket {
    flag_a: u8,
    payload: u32,
    flag_b: u8,
}

#[repr(C)]
pub struct CCompatiblePoint {
    pub x: f64,
    pub y: f64,
}

#[repr(C)]
struct CLayoutPacket {
    flag_a: u8,
    payload: u32,
    flag_b: u8,
}
// ANCHOR_END: repr_c_layout

// ANCHOR: export_rust_to_c
#[unsafe(no_mangle)]
pub extern "C" fn rust_distance_squared(p: CCompatiblePoint) -> f64 {
    p.x * p.x + p.y * p.y
}
// ANCHOR_END: export_rust_to_c

// ANCHOR: ffi_ownership_and_unwind
pub struct EngineHandle {
    multiplier: i32,
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_engine_new(multiplier: i32) -> *mut EngineHandle {
    Box::into_raw(Box::new(EngineHandle { multiplier }))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_engine_free(ptr: *mut EngineHandle) {
    if !ptr.is_null() {
        // SAFETY: `ptr` came from `Box::into_raw` and is freed at most once.
        unsafe { drop(Box::from_raw(ptr)) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_checked_divide(a: i32, b: i32, out: *mut i32) -> c_int {
    if out.is_null() {
        return -1;
    }
    let res = catch_unwind(|| a / b);
    match res {
        Ok(val) => {
            // SAFETY: caller checked non-null writable `out`.
            unsafe { *out = val };
            0
        }
        Err(_) => -1,
    }
}
// ANCHOR_END: ffi_ownership_and_unwind

fn main() {
    println!("[rust -> c] safe_c_abs(-42) = {:?}", safe_c_abs(-42));

    let rust_msg = CString::new("Hello across FFI boundary").unwrap();
    // SAFETY: `CString` guarantees a trailing NUL byte and valid pointer for this scope.
    let c_len = unsafe { strlen(rust_msg.as_ptr()) };
    let back_to_rust: &CStr = rust_msg.as_c_str();
    println!("[cstr] {:?}, strlen = {c_len}", back_to_rust);

    println!(
        "[layout] DefaultRustPacket: size={}, flag_a={}, payload={}, flag_b={}",
        size_of::<DefaultRustPacket>(),
        offset_of!(DefaultRustPacket, flag_a),
        offset_of!(DefaultRustPacket, payload),
        offset_of!(DefaultRustPacket, flag_b),
    );
    println!(
        "[layout] CLayoutPacket:     size={}, flag_a={}, payload={}, flag_b={}",
        size_of::<CLayoutPacket>(),
        offset_of!(CLayoutPacket, flag_a),
        offset_of!(CLayoutPacket, payload),
        offset_of!(CLayoutPacket, flag_b),
    );

    let pt = CCompatiblePoint { x: 3.0, y: 4.0 };
    println!("[c abi export] rust_distance_squared(3.0, 4.0) = {}", rust_distance_squared(pt));

    let handle = rust_engine_new(3);
    // SAFETY: `handle` was just created by `rust_engine_new` and is valid here.
    let result = unsafe { (*handle).multiplier } * 7;
    let mut quot = 0;
    let div_zero_code = rust_checked_divide(10, 0, &raw mut quot);
    // SAFETY: `handle` is freed once using the paired allocator deallocator.
    unsafe { rust_engine_free(handle) };
    println!("[ffi handle & unwind] result={result}, div_zero_code={div_zero_code}, freed cleanly");
}
