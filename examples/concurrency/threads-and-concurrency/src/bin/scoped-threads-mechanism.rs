// ANCHOR: full
use std::marker::PhantomData;
use std::cell::RefCell;
use std::thread::{self, JoinHandle};

// ANCHOR: mini_scope_def
// Minimal pedagogical Scope carrying two lifetime parameters:
// 'scope: execution span of this mini_scope call itself
// 'env:   live span of outer locals borrowed by child threads; 'env must outlive 'scope
pub struct MiniScope<'scope, 'env: 'scope> {
    handles: RefCell<Vec<JoinHandle<()>>>,
    // PhantomData encodes the variance relationship between 'scope and 'env at 0 bytes
    _marker: PhantomData<&'scope &'env ()>,
}

impl<'scope, 'env> MiniScope<'scope, 'env> {
    // Relax thread::spawn's F: 'static bound to F: 'env
    pub fn spawn<F>(&'scope self, f: F)
    where
        F: FnOnce() + Send + 'env,
    {
        // Erase 'env to 'static before passing the closure to OS thread spawning.
        // SAFETY: mini_scope below joins every spawned child thread before returning,
        // so no child thread can outlive 'scope or 'env.
        let boxed: Box<dyn FnOnce() + Send + 'env> = Box::new(f);
        let static_box: Box<dyn FnOnce() + Send + 'static> = unsafe {
            std::mem::transmute(boxed)
        };
        let handle = thread::spawn(static_box);
        self.handles.borrow_mut().push(handle);
    }
}

pub fn mini_scope<'env, F>(body: F)
where
    F: for<'scope> FnOnce(&'scope MiniScope<'scope, 'env>),
{
    let scope = MiniScope {
        handles: RefCell::new(Vec::new()),
        _marker: PhantomData,
    };
    // 1. Run the caller's closure, spawning child threads inside
    body(&scope);

    // 2. Hard exit guardrail: join every spawned thread before mini_scope returns
    for handle in scope.handles.borrow_mut().drain(..) {
        handle.join().unwrap();
    }
}
// ANCHOR_END: mini_scope_def

fn main() {
    // ANCHOR: mini_scope_demo
    let local_nums = vec![10, 20, 30, 40];

    // Borrow stack-allocated local_nums directly inside mini_scope
    mini_scope(|s| {
        s.spawn(|| {
            let sum: i32 = local_nums.iter().sum();
            println!("[mini_scope child] borrowed local sum = {}", sum);
        });
    });

    println!("[main] mini_scope joined safely; local_nums intact: {:?}", local_nums);
    // ANCHOR_END: mini_scope_demo
}
// ANCHOR_END: full
