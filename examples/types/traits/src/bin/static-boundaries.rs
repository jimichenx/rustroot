// Expect: E0308
use std::mem::size_of_val;

trait Summary {
    fn summarize(&self) -> String;
}

struct Article {
    title: String,
}

struct Metric {
    code: u32,
    value: u64,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.title)
    }
}

impl Summary for Metric {
    fn summarize(&self) -> String {
        format!("code #{} = {}", self.code, self.value)
    }
}

// ANCHOR: impl_trait_sugar
fn notify(item: &impl Summary) {
    println!("{}", item.summarize());
}

fn make_default_metric() -> impl Summary {
    Metric { code: 200, value: 10 }
}
// ANCHOR_END: impl_trait_sugar

// ANCHOR: branch_impl_trait
// fn choose_item(is_article: bool) -> impl Summary {
//     if is_article {
//         Article { title: String::from("News") }
//     } else {
//         Metric { code: 200, value: 10 }
//     }
// }
// ANCHOR_END: branch_impl_trait

fn main() {
    // ANCHOR: opaque_size
    let post = Article { title: String::from("Rust 1.0") };
    let status = make_default_metric();
    println!("opaque return size on stack = {} bytes", size_of_val(&status));
    notify(&post);
    notify(&status);
    // ANCHOR_END: opaque_size

    // ANCHOR: hetero_vec
    // let _items = vec![
    //     Article { title: String::from("News") },
    //     Metric { code: 200, value: 10 },
    // ];
    // ANCHOR_END: hetero_vec
}
