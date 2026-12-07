// Expect: E0782
// ANCHOR: define_and_impl
trait Summary {
    fn summarize(&self) -> String;
}

struct Article {
    title: String,
    author: String,
}

struct Metric {
    code: u32,
    value: u64,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{} by {}", self.title, self.author)
    }
}

impl Summary for Metric {
    fn summarize(&self) -> String {
        format!("code #{} = {}", self.code, self.value)
    }
}
// ANCHOR_END: define_and_impl

// ANCHOR: notify_bound
// fn bad_notify(item: Summary) {}

fn notify<T: Summary>(item: &T) {
    println!("[notify] {}", item.summarize());
}
// ANCHOR_END: notify_bound

fn main() {
    let post = Article {
        title: String::from("Rust Root"),
        author: String::from("Ferris"),
    };
    let status = Metric { code: 200, value: 42 };

    notify(&post);
    notify(&status);
}
