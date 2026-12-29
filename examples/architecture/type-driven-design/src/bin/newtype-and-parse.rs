// Expect: E0308 (when uncommenting swapped UserId and OrderId arguments)
use std::fmt;

// ANCHOR: id_newtypes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderId(pub u64);

fn bind_order_to_user(user: UserId, order: OrderId) {
    println!("[id check] bound {:?} to {:?}", order, user);
}
// ANCHOR_END: id_newtypes

// ANCHOR: parse_dont_validate
pub mod account {
    #[derive(Debug, Clone)]
    pub struct Email(String);

    impl Email {
        pub fn parse(raw: String) -> Result<Self, &'static str> {
            let trimmed = raw.trim();
            if trimmed.is_empty() || !trimmed.contains('@') {
                return Err("invalid email: must be non-empty and contain `@`");
            }
            Ok(Self(trimmed.to_string()))
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }
}

fn send_welcome_email(addr: &account::Email) {
    println!("[parsed email] sending welcome email to `{}`", addr.as_str());
}
// ANCHOR_END: parse_dont_validate

// ANCHOR: orphan_rule_wrapper
pub struct PathList(pub Vec<String>);

impl fmt::Display for PathList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(" -> "))
    }
}
// ANCHOR_END: orphan_rule_wrapper

fn main() {
    let uid = UserId(1001);
    let oid = OrderId(9527);
    bind_order_to_user(uid, oid);

    assert_eq!(std::mem::size_of::<UserId>(), std::mem::size_of::<u64>());

    /*
    bind_order_to_user(oid, uid); // E0308: expected `UserId`, found `OrderId`
    */

    let valid_email = account::Email::parse(String::from("  alice@example.com ")).unwrap();
    send_welcome_email(&valid_email);

    let bad_attempt = account::Email::parse(String::from("invalid-email"));
    println!("[rejected] {:?}", bad_attempt);

    let route = PathList(vec![
        String::from("/home"),
        String::from("/course"),
        String::from("/architecture"),
    ]);
    println!("[display wrapper] {}", route);
}
