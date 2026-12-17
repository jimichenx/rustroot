// Expect: E0277
use std::mem::size_of;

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

// ANCHOR: bare_dyn_dst
// fn bad_take(_item: dyn Summary) {}
// ANCHOR_END: bare_dyn_dst

// ANCHOR: choose_item
fn choose_item(is_article: bool) -> Box<dyn Summary> {
    if is_article {
        Box::new(Article { title: String::from("Breaking") })
    } else {
        Box::new(Metric { code: 500, value: 512 })
    }
}
// ANCHOR_END: choose_item

fn main() {
    // ANCHOR: pointer_sizes
    let post = Article { title: String::from("News") };
    let r1: &Article = &post;
    let r2: &dyn Summary = &post;
    println!("size of Article / Metric = {} / {} bytes", size_of::<Article>(), size_of::<Metric>());
    println!("size of &Article         = {} bytes", size_of::<&Article>());
    println!("size of &dyn Summary     = {} bytes", size_of::<&dyn Summary>());
    println!("size of Box<dyn Summary> = {} bytes", size_of::<Box<dyn Summary>>());
    println!("r1 = {}, r2 = {}", r1.summarize(), r2.summarize());
    // ANCHOR_END: pointer_sizes

    // ANCHOR: solve_boundaries
    let status = Metric { code: 200, value: 42 };
    let dashboard: Vec<&dyn Summary> = vec![&post, &status];
    for widget in dashboard {
        println!("dashboard item -> {}", widget.summarize());
    }

    let dynamic_choice = choose_item(false);
    println!("chosen at runtime -> {}", dynamic_choice.summarize());
    // ANCHOR_END: solve_boundaries
}
