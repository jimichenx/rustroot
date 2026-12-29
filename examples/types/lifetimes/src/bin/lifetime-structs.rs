// Expect: E0597

use std::fmt;

// ANCHOR: kv_view_def
struct KvView<'a> {
    key: &'a str,
    value: &'a str,
}
// ANCHOR_END: kv_view_def

// ANCHOR: kv_view_impl
impl<'a> KvView<'a> {
    fn parse(line: &str) -> KvView<'_> {
        let (k, v) = line.split_once('=').unwrap_or((line, ""));
        KvView { key: k, value: v }
    }

    fn key_part(&self) -> &str {
        self.key
    }
}

impl fmt::Display for KvView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{} => {}]", self.key, self.value)
    }
}
// ANCHOR_END: kv_view_impl

fn main() {
    let config_line = String::from("domain=rustroot.cn");
    let view = KvView::parse(&config_line);
    println!("parsed view: {view}, key = {}", view.key_part());

    // let dangling_view: KvView<'_>;
    // {
    //     let temp = String::from("port=8080");
    //     dangling_view = KvView::parse(&temp); // error[E0597]: `temp` does not live long enough
    // }
    // println!("{dangling_view}");
}
