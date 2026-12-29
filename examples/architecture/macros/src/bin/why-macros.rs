// Expect: E0382 (when uncommenting println! after log_by_value(s))

// ANCHOR: println_no_move
fn log_by_value(msg: String) {
    println!("[fn move] {msg}");
}

macro_rules! inspect_borrow {
    ($val:expr) => {
        match &$val {
            borrowed => println!("[macro borrow] {borrowed}"),
        }
    };
}
// ANCHOR_END: println_no_move

// ANCHOR: hygiene_isolation
macro_rules! add_with_temp {
    ($x:expr) => {{
        let temp = 100;
        $x + temp
    }};
}
// ANCHOR_END: hygiene_isolation

fn main() {
    let s = String::from("rust-root");
    println!("[println!] {s}");
    inspect_borrow!(s);
    log_by_value(s);
    // println!("{s}"); // E0382: borrow of moved value: `s`

    let temp = 5;
    let total = add_with_temp!(temp * 2);
    println!("[hygiene] caller temp = {temp}, total = {total}");
}
