// ANCHOR: hrtb_local
fn extract_head_on_local<F>(id: u32, pick: F) -> String
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    let local = format!("req-{id}:payload");
    pick(&local).to_owned()
}

// Bad alternative: `'a` is chosen by the caller and must outlive the whole call,
// so borrowing `local` inside the function fails with E0597.
// fn bad_extract<'a, F: Fn(&'a str) -> &'a str>(id: u32, pick: F) -> String { ... }

#[allow(dead_code)]
trait MyDeserialize<'de> {}
#[allow(dead_code)]
trait MyDeserializeOwned: for<'de> MyDeserialize<'de> {}
// ANCHOR_END: hrtb_local

// ANCHOR: fn_contravariance
fn log_any(msg: &str) {
    println!("logged: {msg}");
}

fn run_with_static_fn(f: fn(&'static str)) {
    f("static-literal");
}
// ANCHOR_END: fn_contravariance

fn main() {
    let head = extract_head_on_local(42, |s| s.split(':').next().unwrap_or(s));
    println!("head = {head}");

    let handler: fn(&'static str) = log_any;
    run_with_static_fn(handler);

    // Opposite direction is rejected (E0308):
    // fn needs_static(msg: &'static str) { println!("{msg}"); }
    // let _bad: for<'a> fn(&'a str) = needs_static;
}
