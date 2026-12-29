// Expect: E0373 (when removing move from the worker closure)
use std::thread;

fn main() {
    // ANCHOR: basic_spawn
    let handle = thread::spawn(|| {
        let mut sum = 0;
        for i in 1..=5 {
            sum += i;
        }
        println!("[worker] done, returning sum");
        sum
    });

    println!("[main] spawned worker, waiting to join...");
    let result = handle.join().unwrap();
    println!("[main] received result = {}", result);
    // ANCHOR_END: basic_spawn

    // ANCHOR: move_spawn
    let task_batch = vec![10, 20, 30];

    let worker = thread::spawn(move || {
        println!("[move worker] took ownership of {:?}", task_batch);
        task_batch.iter().sum::<i32>()
    });

    let batch_sum = worker.join().unwrap();
    println!("[main] batch sum = {}", batch_sum);
    // ANCHOR_END: move_spawn

    // ANCHOR: scoped_threads
    let shared_logs = vec![
        String::from("INFO: server started"),
        String::from("WARN: high memory usage"),
        String::from("INFO: request handled"),
    ];

    thread::scope(|s| {
        s.spawn(|| {
            println!("[scope worker A] total logs = {}", shared_logs.len());
        });

        s.spawn(|| {
            let warn_count = shared_logs.iter().filter(|l| l.starts_with("WARN")).count();
            println!("[scope worker B] warn count = {}", warn_count);
        });
    });

    println!("[main] after scope, first log = {}", shared_logs[0]);
    // ANCHOR_END: scoped_threads
}
