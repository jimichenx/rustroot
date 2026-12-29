use std::sync::{Arc, Mutex, RwLock};
use std::thread;

fn main() {
    // ANCHOR: basic_mutex
    let locked_list = Mutex::new(vec![1, 2]);

    {
        let mut guard = locked_list.lock().unwrap();
        guard.push(3);
    }

    println!("single-thread list = {:?}", locked_list.lock().unwrap());
    // ANCHOR_END: basic_mutex

    // ANCHOR: arc_mutex
    let shared_counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..4 {
        let counter_clone = Arc::clone(&shared_counter);
        let handle = thread::spawn(move || {
            for _ in 0..1000 {
                *counter_clone.lock().unwrap() += 1;
            }
        });
        handles.push(handle);
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("4-thread counter = {}", *shared_counter.lock().unwrap());
    // ANCHOR_END: arc_mutex

    // ANCHOR: rwlock_demo
    let cache = RwLock::new(String::from("v1.0_config"));

    {
        let r1 = cache.read().unwrap();
        let r2 = cache.read().unwrap();
        println!("concurrent read: r1 = {}, r2 = {}", *r1, *r2);
    }

    {
        let mut w = cache.write().unwrap();
        w.push_str("_updated");
    }
    println!("after write: {}", *cache.read().unwrap());
    // ANCHOR_END: rwlock_demo
}
