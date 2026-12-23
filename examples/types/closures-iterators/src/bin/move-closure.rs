// Expect: E0373
use std::mem::size_of_val;

// ANCHOR: dangling_closure
// fn bad_greeter(prefix: String) -> impl Fn(&str) -> String {
//     |target: &str| format!("{prefix}, {target}")
// }
// ANCHOR_END: dangling_closure

// ANCHOR: move_fn_closure
fn make_greeter(prefix: String) -> impl Fn(&str) -> String {
    move |target: &str| format!("{prefix}, {target}")
}

fn call_twice<F>(f: F)
where
    F: Fn(&str) -> String,
{
    println!("{}", f("Rust"));
    println!("{}", f("Root"));
}

fn main() {
    let greet = make_greeter(String::from("Hello"));
    println!("size of move-Fn closure = {}B", size_of_val(&greet));
    call_twice(greet);
}
// ANCHOR_END: move_fn_closure
