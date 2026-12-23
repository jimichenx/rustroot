// Expect: E0382
use std::mem::size_of_val;

fn main() {
    // ANCHOR: closure_syntax
    fn add_one_fn(x: i32) -> i32 {
        x + 1
    }

    let add_one = |x: i32| -> i32 { x + 1 };

    let base = 10;
    let add_base = |x| x + base;

    println!(
        "fn = {}, closure = {}, captured = {}",
        add_one_fn(5),
        add_one(5),
        add_base(5),
    );
    // ANCHOR_END: closure_syntax

    // ANCHOR: closure_sizes
    let empty = |x: i32| x + 1;
    let a = 10i32;
    let b = 20i32;
    let borrow_two = |x: i32| x + a + b;

    println!(
        "empty closure = {}B, borrow_two (&i32, &i32) = {}B",
        size_of_val(&empty),
        size_of_val(&borrow_two),
    );
    println!("empty(5) = {}, borrow_two(5) = {}", empty(5), borrow_two(5));
    // ANCHOR_END: closure_sizes

    // ANCHOR: fn_three_tiers
    let text = String::from("Ferris");
    let read_len = || text.len();
    println!("Fn called twice: {}, {}", read_len(), read_len());

    let mut count = 0;
    let mut inc = || {
        count += 1;
        count
    };
    println!("FnMut called twice: {}, {}", inc(), inc());

    let consume = || text;
    println!("consume closure (holds String) = {}B", size_of_val(&consume));
    let owned: String = consume();
    println!("FnOnce returned: {owned}");

    // let _again = consume();
    // ANCHOR_END: fn_three_tiers
}
