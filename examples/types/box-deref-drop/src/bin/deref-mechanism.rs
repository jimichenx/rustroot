use std::ops::{Deref, DerefMut};

// ANCHOR: my_box_deref
struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(val: T) -> Self {
        MyBox(val)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
// ANCHOR_END: my_box_deref

// ANCHOR: my_box_deref_mut
impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
// ANCHOR_END: my_box_deref_mut

// ANCHOR: generic_deref
fn read_via_deref<P: Deref<Target = i32>>(ptr: P) -> i32 {
    *ptr
}
// ANCHOR_END: generic_deref

fn main() {
    let mut custom = MyBox::new(10);

    let v1 = *custom;
    let v2 = *(Deref::deref(&custom));
    println!("read: *custom = {v1}, expanded = {v2}");

    *custom = 99;
    println!("after write: *custom = {}", *custom);

    let plain_val = 42;
    println!(
        "generic Deref: &i32 -> {}, Box -> {}, MyBox -> {}",
        read_via_deref(&plain_val),
        read_via_deref(Box::new(77)),
        read_via_deref(custom),
    );
}
