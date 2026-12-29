// ANCHOR: longer_and_pick
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn pick_first<'a>(first: &'a str, second: &str) -> &'a str {
    println!("ignoring second = {second}");
    first
}
// ANCHOR_END: longer_and_pick

// ANCHOR: elision
fn first_three_bytes(s: &str) -> &str {
    &s[..3]
}
// ANCHOR_END: elision

fn main() {
    let s1 = String::from("RustRoot");
    let result_first: &str;

    {
        let s2 = String::from("hi");
        let picked = longer(&s1, &s2);
        println!("longer = {picked}");

        result_first = pick_first(&s1, &s2);
    }

    println!(
        "result_first = {}, prefix = {}",
        result_first,
        first_three_bytes(result_first)
    );
}
