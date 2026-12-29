use std::cell::{Cell, RefCell};
use std::rc::Rc;

// ANCHOR: cell_node
#[derive(Debug)]
struct Node {
    val: Cell<i32>,
    next: Option<Rc<Node>>,
}
// ANCHOR_END: cell_node

// ANCHOR: refcell_tracker
trait Messenger {
    fn send(&self, msg: &str);
}

struct MockQueue {
    sent_messages: RefCell<Vec<String>>,
}

impl Messenger for MockQueue {
    fn send(&self, msg: &str) {
        self.sent_messages.borrow_mut().push(String::from(msg));
    }
}
// ANCHOR_END: refcell_tracker

fn main() {
    // ANCHOR: cell_demo
    let shared_node = Rc::new(Node {
        val: Cell::new(10),
        next: None,
    });
    let node_a = Node {
        val: Cell::new(3),
        next: Some(Rc::clone(&shared_node)),
    };
    let node_b = Node {
        val: Cell::new(4),
        next: Some(Rc::clone(&shared_node)),
    };

    shared_node.val.set(99);

    println!(
        "After set(99): node_a.next = {}, node_b.next = {}",
        node_a.next.as_ref().unwrap().val.get(),
        node_b.next.as_ref().unwrap().val.get()
    );
    // ANCHOR_END: cell_demo

    // ANCHOR: refcell_demo
    let queue = MockQueue {
        sent_messages: RefCell::new(Vec::new()),
    };

    queue.send("handshake_init");
    queue.send("heartbeat_ok");

    {
        let reader_1 = queue.sent_messages.borrow();
        let reader_2 = queue.sent_messages.borrow();
        println!("Active readers = 2: len = {}, first = {}", reader_1.len(), reader_2[0]);

        // Calling queue.send("boom") here would panic with BorrowMutError.
    }

    queue.send("session_closed");
    println!("Final messages: {:?}", queue.sent_messages.borrow());
    // ANCHOR_END: refcell_demo
}
