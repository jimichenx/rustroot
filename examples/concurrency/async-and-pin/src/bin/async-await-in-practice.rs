// Expect: error "future cannot be sent between threads safely" when uncommenting the spawn check below
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// ANCHOR: async_tasks
async fn fetch_user_name(user_id: u64) -> String {
    tokio::time::sleep(Duration::from_millis(50)).await;
    format!("Alice(#{})", user_id)
}

async fn fetch_user_orders(user_id: u64) -> Vec<String> {
    tokio::time::sleep(Duration::from_millis(50)).await;
    vec![format!("order-{}-A", user_id), format!("order-{}-B", user_id)]
}
// ANCHOR_END: async_tasks

// ANCHOR: mutex_across_await
async fn record_and_notify(counter: Arc<Mutex<u64>>, user_id: u64) {
    let current_count = {
        let mut guard = counter.lock().unwrap();
        *guard += 1;
        *guard
    };

    tokio::time::sleep(Duration::from_millis(20)).await;
    println!("  [task #{}] notified, total count = {}", user_id, current_count);
}
// ANCHOR_END: mutex_across_await

/*
async fn bad_hold_guard_across_await(counter: Arc<Mutex<u64>>) {
    let mut guard = counter.lock().unwrap();
    *guard += 1;
    tokio::time::sleep(Duration::from_millis(20)).await;
    println!("count = {}", *guard);
}

fn _check_spawn_error(c: Arc<Mutex<u64>>) {
    tokio::spawn(bad_hold_guard_across_await(c)); // error: future cannot be sent between threads safely
}
*/

// ANCHOR: async_in_trait
trait ProfileStore {
    async fn load(&self, id: u64) -> String;
}

struct MemStore;

impl ProfileStore for MemStore {
    async fn load(&self, id: u64) -> String {
        format!("mem-profile-{id}")
    }
}

async fn load_static<S: ProfileStore>(store: &S, id: u64) -> String {
    store.load(id).await
}

// fn _not_dyn(_s: &dyn ProfileStore) {} // error[E0038]

trait DynProfileStore {
    fn load(&self, id: u64) -> Pin<Box<dyn Future<Output = String> + Send + '_>>;
}

impl DynProfileStore for MemStore {
    fn load(&self, id: u64) -> Pin<Box<dyn Future<Output = String> + Send + '_>> {
        Box::pin(async move { format!("dyn-profile-{id}") })
    }
}
// ANCHOR_END: async_in_trait

// ANCHOR: tokio_main
#[tokio::main]
async fn main() {
    let start_seq = Instant::now();
    let name = fetch_user_name(1).await;
    let orders = fetch_user_orders(1).await;
    println!(
        "[1. sequential .await] {} & {:?} ({:?})",
        name,
        orders,
        start_seq.elapsed()
    );

    let start_join = Instant::now();
    let local_prefix = String::from("VIP");
    let (name, orders) = tokio::join!(
        async {
            let n = fetch_user_name(2).await;
            format!("{}-{}", local_prefix, n)
        },
        fetch_user_orders(2)
    );
    println!(
        "[2. tokio::join!] {} & {:?} ({:?})",
        name,
        orders,
        start_join.elapsed()
    );

    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for id in 1..=3 {
        let counter_cloned = Arc::clone(&counter);
        let handle = tokio::spawn(async move {
            record_and_notify(counter_cloned, id).await;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.await.unwrap();
    }

    let heavy_hash = tokio::task::spawn_blocking(|| {
        std::thread::sleep(Duration::from_millis(10));
        "sha256:9f86d081884c7d659a2feaa0c55ad015"
    })
    .await
    .unwrap();
    println!("[4. spawn_blocking] {}", heavy_hash);

    let p_static = load_static(&MemStore, 7).await;
    let dyn_store: Box<dyn DynProfileStore> = Box::new(MemStore);
    let p_dyn = dyn_store.load(8).await;
    println!("[5. async in trait] {p_static}, {p_dyn}");
}
// ANCHOR_END: tokio_main
