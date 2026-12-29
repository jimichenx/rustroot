// Expect: E0277 (when sharing RefCell across threads via Arc)
use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use std::thread;

// ANCHOR: auto_trait_struct
#[derive(Debug)]
struct AppReport {
    title: String,
    code: u32,
}
// ANCHOR_END: auto_trait_struct

fn main() {
    // ANCHOR: send_and_sync_demo
    let report = AppReport {
        title: String::from("daily_health"),
        code: 200,
    };

    thread::scope(|s| {
        s.spawn(|| println!("[Sync read A] title = {}", report.title));
        s.spawn(|| println!("[Sync read B] code = {}", report.code));
    });

    let handle = thread::spawn(move || {
        println!("[Send move] consumed report: {:?}", report);
    });
    handle.join().unwrap();
    // ANCHOR_END: send_and_sync_demo

    // ANCHOR: refcell_send_not_sync
    let solo_cell = RefCell::new(vec![1, 2]);

    let cell_worker = thread::spawn(move || {
        solo_cell.borrow_mut().push(3);
        println!("[RefCell moved] vec = {:?}", solo_cell.borrow());
    });
    cell_worker.join().unwrap();

    // Sharing Arc<RefCell<T>> across threads fails with E0277 (`Sync` is not implemented).
    let shared_safe = Arc::new(Mutex::new(vec![10, 20]));
    let cloned = Arc::clone(&shared_safe);
    thread::spawn(move || {
        cloned.lock().unwrap().push(30);
    })
    .join()
    .unwrap();
    println!("[Arc<Mutex<T>>] vec = {:?}", shared_safe.lock().unwrap());
    // ANCHOR_END: refcell_send_not_sync
}
