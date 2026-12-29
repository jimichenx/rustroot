// Expect: E0382 (when reading report after tx.send(report))
use std::sync::mpsc;
use std::thread;

// ANCHOR: log_entry
#[derive(Debug)]
struct LogReport {
    worker_id: u32,
    payload: String,
}
// ANCHOR_END: log_entry

fn main() {
    // ANCHOR: basic_channel
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let report = LogReport {
            worker_id: 1,
            payload: String::from("chunk_01_parsed"),
        };

        tx.send(report).unwrap();
        // println!("{:?}", report); // E0382: borrow of moved value
    });

    let received = rx.recv().unwrap();
    println!(
        "[main] received worker #{} -> {}",
        received.worker_id, received.payload
    );
    // ANCHOR_END: basic_channel

    // ANCHOR: multi_producer
    let (tx, rx) = mpsc::channel();

    for id in 1..=3 {
        let tx_clone = tx.clone();
        thread::spawn(move || {
            let msg = format!("worker #{} output", id);
            tx_clone.send(msg).unwrap();
        });
    }

    drop(tx);

    for message in rx {
        println!("[collector] got: {}", message);
    }
    println!("[collector] all senders dropped, channel closed");
    // ANCHOR_END: multi_producer
}
