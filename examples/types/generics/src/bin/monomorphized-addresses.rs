use std::mem::size_of;

#[inline(never)]
fn swap_tuple<T>(a: T, b: T) -> (T, T) {
    (b, a)
}

fn main() {
    let (x, y) = swap_tuple(1u8, 2u8);
    let (m, n) = swap_tuple(10u64, 20u64);
    let (s1, s2) = swap_tuple(String::from("a"), String::from("b"));

    let fn_u8: fn(u8, u8) -> (u8, u8) = swap_tuple::<u8>;
    let fn_u64: fn(u64, u64) -> (u64, u64) = swap_tuple::<u64>;
    let fn_string: fn(String, String) -> (String, String) = swap_tuple::<String>;

    let (a1, a2, a3) = (fn_u8 as usize, fn_u64 as usize, fn_string as usize);
    println!("u8     ({}B) -> ({x}, {y}), code addr = {a1:#x}", size_of::<u8>());
    println!("u64    ({}B) -> ({m}, {n}), code addr = {a2:#x}", size_of::<u64>());
    println!("String ({}B) -> ({s1}, {s2}), code addr = {a3:#x}", size_of::<String>());
    println!("distinct addresses? {}", a1 != a2 && a2 != a3 && a1 != a3);
}
