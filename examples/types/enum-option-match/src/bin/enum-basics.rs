#![allow(dead_code)]

// ANCHOR: direction
#[derive(Debug)]
enum Direction {
    North,
    South,
    East,
    West,
}
// ANCHOR_END: direction

// ANCHOR: role_def
#[derive(Debug)]
enum Role {
    Guest,
    Member(u64),
    Admin { dept_id: u64, security_key: u64 },
}

impl Role {
    fn inspect(&self) {
        println!("role = {self:?}");
    }
}
// ANCHOR_END: role_def

fn main() {
    // ANCHOR: direction_use
    let dir = Direction::North;
    println!("heading: {dir:?}");
    // ANCHOR_END: direction_use

    // ANCHOR: role_use
    let r1 = Role::Guest;
    let r2 = Role::Member(500);
    let r3 = Role::Admin {
        dept_id: 1,
        security_key: 9999,
    };

    r2.inspect();
    r3.inspect();

    let roles: [Role; 3] = [r1, r2, r3];
    println!("total roles = {}", roles.len());
    // ANCHOR_END: role_use
}
