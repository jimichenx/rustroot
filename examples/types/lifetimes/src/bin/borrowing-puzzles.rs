// ANCHOR: reborrow
fn add_ten(target: &mut i32) {
    *target += 10;
}
// ANCHOR_END: reborrow

// ANCHOR: split_borrow
struct Editor {
    buffer: String,
    cursor: usize,
}

impl Editor {
    fn log_cursor(cursor: usize) {
        println!("cursor at {cursor}");
    }
}
// ANCHOR_END: split_borrow

// ANCHOR: indexed_token
struct IndexedToken {
    raw: String,
    key_span: (usize, usize),
}

impl IndexedToken {
    fn new(raw: String, key_span: (usize, usize)) -> Self {
        IndexedToken { raw, key_span }
    }

    fn key(&self) -> &str {
        &self.raw[self.key_span.0..self.key_span.1]
    }
}
// ANCHOR_END: indexed_token

fn main() {
    let mut val = 20;
    let r1: &mut i32 = &mut val;
    add_ten(r1);
    *r1 += 5;
    println!("after reborrow: *r1 = {r1}");

    let mut editor = Editor {
        buffer: String::from("fn main() "),
        cursor: 10,
    };
    let buf_mut: &mut String = &mut editor.buffer;
    Editor::log_cursor(editor.cursor);
    buf_mut.push_str("{}");
    println!("editor buffer = {}", editor.buffer);

    let token = IndexedToken::new(String::from("host=rustroot.cn"), (0, 4));
    let moved_token = token;
    println!("moved_token key = {}", moved_token.key());
}
