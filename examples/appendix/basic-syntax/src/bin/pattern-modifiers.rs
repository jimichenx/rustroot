// Expect: E0382

// ANCHOR: guard_and_at
fn classify(packet: (u16, &[u8])) {
    match packet {
        (code @ 400..=499, _) => println!("client err: {code}"),
        (200, body) if body.len() > 4 => println!("large ok: {}B", body.len()),
        (200, _) => println!("small ok"),
        (code, [b'P', rest @ ..]) => println!("code {code}, payload = {}B", rest.len()),
        (code, _) => println!("other: {code}"),
    }
}
// ANCHOR_END: guard_and_at

fn main() {
    // ANCHOR: underscore_move
    let ticket = Some(String::from("T-1024"));

    if let Some(_) = ticket {
        println!("has ticket");
    }
    println!("still valid: {ticket:?}");

    // if let Some(_s) = ticket {
    //     println!("moved into _s");
    // }
    // println!("after _s: {ticket:?}");
    // ANCHOR_END: underscore_move

    classify((403, b""));
    classify((200, b"hello world"));
    classify((200, b"ok"));
    classify((100, b"PING"));
    classify((100, b"RAW"));
}
