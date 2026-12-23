// Expect: E0382
fn main() {
    // ANCHOR: for_basics
    for i in 0..3 {
        println!("half-open: {i}");
    }

    for i in 1..=3 {
        println!("inclusive: {i}");
    }

    for (idx, port) in [(0, 80), (1, 443)] {
        println!("slot {idx} -> port {port}");
    }
    // ANCHOR_END: for_basics

    // ANCHOR: three_modes
    let mut names = vec![String::from("Rust"), String::from("Root")];

    for s in &names {
        let _: &String = s;
        println!("read: {s} (len = {})", s.len());
    }

    for s in &mut names {
        let _: &mut String = s;
        s.push('!');
    }
    println!("after mut loop: {names:?}");

    for s in names {
        let _: String = s;
        println!("consumed: {s}");
    }

    // println!("still here? {names:?}");
    // ANCHOR_END: three_modes

    // ANCHOR: manual_expand
    let sample = vec![10, 20];

    for n in &sample {
        println!("for:    {n}");
    }

    {
        let mut iter = IntoIterator::into_iter(&sample);
        while let Some(n) = iter.next() {
            println!("manual: {n}");
        }
    }
    // ANCHOR_END: manual_expand
}
