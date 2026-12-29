// Expect: E0277 (when uncommenting std::mem::swap on pinned !Unpin futures)
use std::future::Future;
use std::marker::PhantomPinned;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

// ANCHOR: self_ref_sim
struct SelfRefStateMachine {
    buf: [u8; 4],
    slice_ptr: *const u8,
    _pin: PhantomPinned,
}

impl SelfRefStateMachine {
    fn new(data: [u8; 4]) -> Self {
        Self {
            buf: data,
            slice_ptr: std::ptr::null(),
            _pin: PhantomPinned,
        }
    }

    fn poll_first_step(self: Pin<&mut Self>) {
        let buf_addr = self.buf.as_ptr();
        // SAFETY: only stores the address of `self.buf` inside the pinned object without moving it.
        unsafe {
            let this = self.get_unchecked_mut();
            this.slice_ptr = buf_addr;
        }
    }

    fn inspect_addresses(&self, label: &str) {
        println!(
            "[{}] buf = {:p} | slice_ptr = {:p} | match = {}",
            label,
            self.buf.as_ptr(),
            self.slice_ptr,
            std::ptr::eq(self.buf.as_ptr(), self.slice_ptr)
        );
    }
}
// ANCHOR_END: self_ref_sim

// ANCHOR: real_async_pin
async fn parse_packet_header() -> u8 {
    let buf: [u8; 4] = [104, 105, 33, 0];
    let first_byte_ref: &u8 = &buf[0];

    std::future::ready(()).await;

    *first_byte_ref
}
// ANCHOR_END: real_async_pin

// ANCHOR: pin_demo
fn main() {
    println!("=== 1. phase 0 (before self-ref): move is allowed ===");
    let raw_state = SelfRefStateMachine::new([10, 20, 30, 40]);
    let moved_state = raw_state;

    println!("\n=== 2. first poll establishes self-ref, pinned in place ===");
    let mut pinned_a = std::pin::pin!(moved_state);
    pinned_a.as_mut().poll_first_step();
    pinned_a.inspect_addresses("pinned_a");

    /*
    let mut pinned_b = std::pin::pin!(SelfRefStateMachine::new([1, 2, 3, 4]));
    std::mem::swap(pinned_a.get_mut(), pinned_b.get_mut()); // E0277
    */

    println!("\n=== 3. two standard ways to pin !Unpin futures ===");
    let mut stack_pinned_fut = std::pin::pin!(parse_packet_header());
    let mut heap_pinned_fut: Pin<Box<dyn Future<Output = u8>>> = Box::pin(parse_packet_header());

    let mut cx = Context::from_waker(Waker::noop());
    if let Poll::Ready(val) = stack_pinned_fut.as_mut().poll(&mut cx) {
        println!("  [stack: std::pin::pin!] result = {}", val);
    }
    if let Poll::Ready(val) = heap_pinned_fut.as_mut().poll(&mut cx) {
        println!("  [heap:  Box::pin]       result = {}", val);
    }
}
// ANCHOR_END: pin_demo
