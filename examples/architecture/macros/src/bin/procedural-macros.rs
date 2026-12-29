use std::fmt;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

// ANCHOR: derive_desugar
#[derive(Debug, PartialEq)]
struct DerivedPoint {
    x: i32,
    y: i32,
}

struct ExpandedPoint {
    x: i32,
    y: i32,
}

impl fmt::Debug for ExpandedPoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExpandedPoint")
            .field("x", &self.x)
            .field("y", &self.y)
            .finish()
    }
}

impl PartialEq for ExpandedPoint {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}
// ANCHOR_END: derive_desugar

// ANCHOR: attr_desugar
fn mini_block_on<F: Future>(fut: F) -> F::Output {
    let mut pinned = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    match pinned.as_mut().poll(&mut cx) {
        Poll::Ready(val) => val,
        Poll::Pending => panic!("demo future should complete immediately"),
    }
}

async fn fetch_port() -> u16 {
    8080
}

fn expanded_async_entry() -> u16 {
    mini_block_on(async {
        let port = fetch_port().await;
        port + 1
    })
}
// ANCHOR_END: attr_desugar

fn main() {
    let p1 = DerivedPoint { x: 3, y: 4 };
    let p2 = ExpandedPoint { x: 3, y: 4 };
    println!("[derive] {p1:?} | eq = {}", p1 == DerivedPoint { x: 3, y: 4 });
    println!("[manual] {p2:?} | eq = {}", p2 == ExpandedPoint { x: 3, y: 4 });

    let bound_port = expanded_async_entry();
    println!("[attr] async entry returned port = {bound_port}");
}
