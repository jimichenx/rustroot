use std::ffi::{CStr, CString, c_char, c_int};
use std::mem::{offset_of, size_of};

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
}
