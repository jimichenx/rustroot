use std::sync::Arc;
use std::thread;

// ANCHOR: config_def
#[derive(Debug)]
struct AppConfig {
    region: String,
    max_connections: u32,
}
// ANCHOR_END: config_def

fn main() {
    // ANCHOR: arc_demo
    let config = Arc::new(AppConfig {
        region: String::from("ap-northeast-1"),
        max_connections: 1024,
    });
    println!("initial strong = {}", Arc::strong_count(&config));

    let mut handles = Vec::new();

    for worker_id in 1..=2 {
        let config_for_worker = Arc::clone(&config);

        let handle = thread::spawn(move || {
            println!(
                "[worker #{}] region = {}, max_conn = {}",
                worker_id, config_for_worker.region, config_for_worker.max_connections
            );
        });
        handles.push(handle);
    }

    println!("[main] still holds config, strong = {}", Arc::strong_count(&config));

    for h in handles {
        h.join().unwrap();
    }

    println!("[main] all workers joined, final strong = {}", Arc::strong_count(&config));
    // ANCHOR_END: arc_demo
}
