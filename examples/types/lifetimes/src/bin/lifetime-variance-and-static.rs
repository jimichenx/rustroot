// Expect: E0597

use std::fmt::Debug;

fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

// ANCHOR: static_bound
fn accept_owned_or_static<T: 'static + Debug>(item: T) {
    println!("accepted T: 'static -> {item:?}");
}
// ANCHOR_END: static_bound

fn main() {
    let global_lit: &'static str = "ALWAYS_ALIVE";
    let outer_string = String::from("outer_scope");
    {
        let inner_string = String::from("in");
        let res1 = longer(global_lit, &inner_string);
        let res2 = longer(&outer_string, &inner_string);
        println!("converged in inner scope: res1 = {res1}, res2 = {res2}");
    }

    // ANCHOR: static_bound_calls
    accept_owned_or_static(global_lit);

    let local_string = String::from("short-lived local String");
    accept_owned_or_static(local_string);

    // let another_local = String::from("temp");
    // accept_owned_or_static(&another_local); // error[E0597]: `another_local` does not live long enough
    // ANCHOR_END: static_bound_calls
}
