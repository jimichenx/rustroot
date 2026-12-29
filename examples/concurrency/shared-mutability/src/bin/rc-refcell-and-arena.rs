use std::cell::RefCell;
use std::rc::{Rc, Weak};

// ANCHOR: rc_refcell_node
type NodeHandle = Rc<RefCell<BiNode>>;

#[derive(Debug)]
struct BiNode {
    val: i32,
    next: Option<NodeHandle>,
    prev: Option<Weak<RefCell<BiNode>>>,
}
// ANCHOR_END: rc_refcell_node

// ANCHOR: arena_graph
#[derive(Debug)]
struct ArenaNode {
    val: i32,
    prev: Option<usize>,
    next: Option<usize>,
}

struct ListArena {
    nodes: Vec<ArenaNode>,
}

impl ListArena {
    fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    fn alloc(&mut self, val: i32) -> usize {
        let id = self.nodes.len();
        self.nodes.push(ArenaNode {
            val,
            prev: None,
            next: None,
        });
        id
    }

    fn link(&mut self, first_id: usize, second_id: usize) {
        self.nodes[first_id].next = Some(second_id);
        self.nodes[second_id].prev = Some(first_id);
    }
}
// ANCHOR_END: arena_graph

fn main() {
    // ANCHOR: rc_refcell_demo
    let first = Rc::new(RefCell::new(BiNode {
        val: 10,
        next: None,
        prev: None,
    }));

    let second = Rc::new(RefCell::new(BiNode {
        val: 20,
        next: None,
        prev: Some(Rc::downgrade(&first)),
    }));

    first.borrow_mut().next = Some(Rc::clone(&second));

    if let Some(next_rc) = &first.borrow().next {
        next_rc.borrow_mut().val += 5;
    }

    println!(
        "Rc<RefCell>: first = {}, first->next = {}, second->prev = {}",
        first.borrow().val,
        first.borrow().next.as_ref().unwrap().borrow().val,
        second.borrow().prev.as_ref().unwrap().upgrade().unwrap().borrow().val
    );
    // ANCHOR_END: rc_refcell_demo

    // ANCHOR: arena_demo
    let mut arena = ListArena::new();
    let n1 = arena.alloc(10);
    let n2 = arena.alloc(20);

    arena.link(n1, n2);
    if let Some(next_id) = arena.nodes[n1].next {
        arena.nodes[next_id].val += 5;
    }

    let next_id = arena.nodes[n1].next.unwrap();
    let prev_id = arena.nodes[n2].prev.unwrap();
    println!(
        "Arena: n1 = {}, n1->next = {}, n2->prev = {}",
        arena.nodes[n1].val, arena.nodes[next_id].val, arena.nodes[prev_id].val
    );
    // ANCHOR_END: arena_demo
}
