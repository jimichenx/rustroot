// Expect: E0038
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

// ANCHOR: dispatch_pair
fn notify_static<T: Summary>(item: &T) -> String {
    item.summarize()
}

fn notify_dynamic(item: &dyn Summary) -> String {
    item.summarize()
}
// ANCHOR_END: dispatch_pair

// ANCHOR: not_dyn_compatible
#[allow(dead_code)]
trait NotDynCompatible {
    fn clone_self(&self) -> Self;
    fn make_default() -> u32;
    fn tag<U>(&self, extra: U) -> u32;
}
// ANCHOR_END: not_dyn_compatible

fn main() {
    let post = Article { title: String::from("Rust") };
    let status = Metric { code: 200, value: 99 };

    // ANCHOR: call_pair
    println!("static:  {} | {}", notify_static(&post), notify_static(&status));
    println!("dynamic: {} | {}", notify_dynamic(&post), notify_dynamic(&status));
    // ANCHOR_END: call_pair

    // let _bad: &dyn NotDynCompatible;
}
