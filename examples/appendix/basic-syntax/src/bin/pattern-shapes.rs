struct Point {
    x: i32,
    y: i32,
}

enum Event {
    Quit,
    Click(Point),
}

// ANCHOR: literal_and_range
fn status_group(code: u16) -> &'static str {
    match code {
        200 | 204 => "success",
        400..=499 => "client error",
        500..=599 => "server error",
        _ => "other",
    }
}
// ANCHOR_END: literal_and_range

// ANCHOR: nested_struct
fn handle_event(ev: &Event) {
    match ev {
        Event::Click(Point { x: px, y: 0 }) => println!("on x-axis at {px}"),
        Event::Click(Point { y, .. }) => println!("off axis, y = {y}"),
        Event::Quit => println!("quit"),
    }
}
// ANCHOR_END: nested_struct

// ANCHOR: slice_pattern
fn parse_args(args: &[&str]) {
    match args {
        [] => println!("no args"),
        ["help"] => println!("help mode"),
        [first, .., last] => println!("span: {first} -> {last}"),
        [only] => println!("single: {only}"),
    }
}
// ANCHOR_END: slice_pattern

fn main() {
    println!("204 -> {}, 404 -> {}", status_group(204), status_group(404));

    handle_event(&Event::Click(Point { x: 12, y: 0 }));
    handle_event(&Event::Click(Point { x: 3, y: 8 }));
    handle_event(&Event::Quit);

    parse_args(&[]);
    parse_args(&["help"]);
    parse_args(&["version"]);
    parse_args(&["build", "--release", "app"]);
}
