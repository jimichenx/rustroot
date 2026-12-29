// ANCHOR: state_enum
enum OrderFlowStateMachine {
    Start { username: String },
    WaitingUserId,
    WaitingOrders { user_id: u64 },
    Done,
}
// ANCHOR_END: state_enum

// ANCHOR: state_step
impl OrderFlowStateMachine {
    fn step(&mut self) -> Option<String> {
        match self {
            OrderFlowStateMachine::Start { username } => {
                println!("[state 0] query user `{}` -> yield thread", username);
                *self = OrderFlowStateMachine::WaitingUserId;
                None
            }
            OrderFlowStateMachine::WaitingUserId => {
                let resolved_id = 42;
                println!(
                    "[state 1] got user_id = {}, query orders -> yield thread",
                    resolved_id
                );
                *self = OrderFlowStateMachine::WaitingOrders { user_id: resolved_id };
                None
            }
            OrderFlowStateMachine::WaitingOrders { user_id } => {
                let result = format!("3 orders for user #{}", user_id);
                println!("[state 2] orders ready, task complete");
                *self = OrderFlowStateMachine::Done;
                Some(result)
            }
            OrderFlowStateMachine::Done => None,
        }
    }
}
// ANCHOR_END: state_step

fn main() {
    // ANCHOR: drive_loop
    let mut task = OrderFlowStateMachine::Start {
        username: String::from("alice"),
    };

    println!("=== event loop driving state machine ===");
    loop {
        if let Some(final_orders) = task.step() {
            println!("=== result: {} ===", final_orders);
            break;
        }
        println!("  (waiting on I/O; worker switches to other tasks)");
    }
    // ANCHOR_END: drive_loop
}
