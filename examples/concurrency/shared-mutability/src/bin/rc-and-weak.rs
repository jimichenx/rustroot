use std::rc::{Rc, Weak};

// ANCHOR: list_node
#[derive(Debug)]
struct Node {
    val: i32,
    next: Option<Rc<Node>>,
}
// ANCHOR_END: list_node

// ANCHOR: tree_weak
#[derive(Debug)]
struct BiNode {
    val: i32,
    prev: Option<Weak<BiNode>>,
}
// ANCHOR_END: tree_weak

fn main() {
    // ANCHOR: rc_share
    let shared_node = Rc::new(Node {
        val: 10,
        next: None,
    });
    println!("After creating shared_node, strong = {}", Rc::strong_count(&shared_node));

    let node_a = Node {
        val: 3,
        next: Some(Rc::clone(&shared_node)),
    };
    println!("After node_a joins, strong = {}", Rc::strong_count(&shared_node));

    {
        let node_b = Node {
            val: 4,
            next: Some(Rc::clone(&shared_node)),
        };
        println!("After node_b joins, strong = {}", Rc::strong_count(&shared_node));
        println!("node_b.next.val = {}", node_b.next.as_ref().unwrap().val);
    }

    println!("After node_b leaves, strong = {}", Rc::strong_count(&shared_node));
    println!(
        "node_a (val={}) still sees next.val = {}",
        node_a.val,
        node_a.next.as_ref().unwrap().val
    );
    // ANCHOR_END: rc_share

    // ANCHOR: weak_demo
    let second_node: BiNode;

    {
        let first_node = Rc::new(BiNode {
            val: 1,
            prev: None,
        });

        second_node = BiNode {
            val: 2,
            prev: Some(Rc::downgrade(&first_node)),
        };

        println!(
            "Inside scope: strong = {}, weak = {}",
            Rc::strong_count(&first_node),
            Rc::weak_count(&first_node)
        );

        if let Some(prev_rc) = second_node.prev.as_ref().unwrap().upgrade() {
            println!("Node {} upgraded prev: val = {}", second_node.val, prev_rc.val);
        }
    }

    println!(
        "After first_node leaves, node {} upgrade result: {:?}",
        second_node.val,
        second_node.prev.as_ref().unwrap().upgrade()
    );
    // ANCHOR_END: weak_demo
}
