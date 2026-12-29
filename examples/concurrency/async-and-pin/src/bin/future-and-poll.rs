use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Wake, Waker};

// ANCHOR: custom_future
struct QueryUserFuture {
    username: String,
    io_completed: bool,
}

impl QueryUserFuture {
    fn new(username: &str) -> Self {
        Self {
            username: username.to_string(),
            io_completed: false,
        }
    }
}

impl Future for QueryUserFuture {
    type Output = u64;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();

        if !this.io_completed {
            println!(
                "  [QueryUserFuture::poll] poll 1: send query for `{}`, not ready",
                this.username
            );
            this.io_completed = true;

            let waker: Waker = cx.waker().clone();
            println!("  [event loop] data arrived, calling waker.wake()");
            waker.wake();

            Poll::Pending
        } else {
            println!("  [QueryUserFuture::poll] poll 2: ready, returning user_id = 42");
            Poll::Ready(42)
        }
    }
}
// ANCHOR_END: custom_future

// ANCHOR: async_fn_caller
async fn fetch_user_profile(username: &str) -> String {
    println!("[fetch_user_profile] start, awaiting QueryUserFuture");
    let user_id = QueryUserFuture::new(username).await;
    println!("[fetch_user_profile] resumed with user_id = {}", user_id);
    format!("user {} (ID: #{})", username, user_id)
}
// ANCHOR_END: async_fn_caller

// ANCHOR: mini_executor
struct TaskReadySignal {
    is_ready: AtomicBool,
}

impl Wake for TaskReadySignal {
    fn wake(self: Arc<Self>) {
        self.is_ready.store(true, Ordering::SeqCst);
    }
}

fn main() {
    println!("1. build future (body does not run yet)");
    let future = fetch_user_profile("alice");
    println!("2. future built, starting first poll\n");

    let mut pinned_future = std::pin::pin!(future);

    let signal = Arc::new(TaskReadySignal {
        is_ready: AtomicBool::new(true),
    });
    let waker = Waker::from(Arc::clone(&signal));
    let mut cx = Context::from_waker(&waker);

    let mut poll_round = 0;
    while signal.is_ready.swap(false, Ordering::SeqCst) {
        poll_round += 1;
        println!("--- executor poll #{} ---", poll_round);
        match pinned_future.as_mut().poll(&mut cx) {
            Poll::Pending => {
                println!("--- poll #{} -> Pending (yielded) ---\n", poll_round);
            }
            Poll::Ready(profile) => {
                println!("--- poll #{} -> Ready: `{}` ---", poll_round, profile);
                break;
            }
        }
    }
}
// ANCHOR_END: mini_executor
