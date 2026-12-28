// Expect: E0040

// ANCHOR: session_types
struct TrackedPart(&'static str);

impl Drop for TrackedPart {
    fn drop(&mut self) {
        println!("  [Drop Part] {}", self.0);
    }
}

struct Session {
    id: u32,
    first_field: TrackedPart,
    second_field: TrackedPart,
}

impl Session {
    fn describe(&self) {
        println!(
            "Session #{} holds ({}, {})",
            self.id, self.first_field.0, self.second_field.0
        );
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        println!("[Drop Session #{}] custom cleanup before fields", self.id);
    }
}
// ANCHOR_END: session_types

// ANCHOR: raii_guard
struct LockGuard {
    resource_name: &'static str,
}

impl LockGuard {
    fn acquire(resource_name: &'static str) -> Self {
        println!("[LockGuard] acquired lock on '{resource_name}'");
        LockGuard { resource_name }
    }
}

impl Drop for LockGuard {
    fn drop(&mut self) {
        println!("[LockGuard] auto-released lock on '{}'", self.resource_name);
    }
}

fn process_request(early_exit: bool) {
    let _guard = LockGuard::acquire("db_conn_pool");
    println!("  processing step 1...");
    if early_exit {
        println!("  early return triggered");
        return;
    }
    println!("  processing step 2...");
}
// ANCHOR_END: raii_guard

fn main() {
    println!("=== 1. Early drop & reverse drop order ===");
    // ANCHOR: early_and_order
    {
        let s1 = Session {
            id: 1,
            first_field: TrackedPart("s1.first_field"),
            second_field: TrackedPart("s1.second_field"),
        };
        let s2 = Session {
            id: 2,
            first_field: TrackedPart("s2.first_field"),
            second_field: TrackedPart("s2.second_field"),
        };
        let s3 = Session {
            id: 3,
            first_field: TrackedPart("s3.first_field"),
            second_field: TrackedPart("s3.second_field"),
        };
        s1.describe();
        s2.describe();
        s3.describe();

        // s1.drop(); // error[E0040]: explicit use of destructor method
        println!("calling drop(s1) manually before scope ends:");
        drop(s1);
        println!("after drop(s1), s2 and s3 are still alive");
    }
    // ANCHOR_END: early_and_order

    println!("\n=== 2. RAII Guard on early return ===");
    process_request(true);
}
