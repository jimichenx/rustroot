use std::mem::size_of;

// ANCHOR: composition_reuse
struct ChannelMeta {
    tag: &'static str,
    max_retries: u8,
}

trait Notifier {
    fn send(&self, msg: &str) -> String;

    fn alert(&self, msg: &str) -> String {
        format!("[ALERT] {}", self.send(msg))
    }
}

struct EmailNotifier {
    meta: ChannelMeta,
    addr: &'static str,
}

struct WebhookNotifier {
    meta: ChannelMeta,
    url: &'static str,
}
// ANCHOR_END: composition_reuse

// ANCHOR: closed_enum
enum PaymentMethod {
    Cash,
    Card { last4: u16 },
    Wallet { provider: &'static str },
}

impl PaymentMethod {
    fn pay(&self, amount_cents: u64) -> String {
        match self {
            PaymentMethod::Cash => format!("paid {amount_cents}c in cash"),
            PaymentMethod::Card { last4 } => format!("charged {amount_cents}c to card *{last4}"),
            PaymentMethod::Wallet { provider } => format!("paid {amount_cents}c via {provider}"),
        }
    }
}
// ANCHOR_END: closed_enum

// ANCHOR: open_trait
impl Notifier for EmailNotifier {
    fn send(&self, msg: &str) -> String {
        format!("[{} r={}] Email to {}: {msg}", self.meta.tag, self.meta.max_retries, self.addr)
    }
}

impl Notifier for WebhookNotifier {
    fn send(&self, msg: &str) -> String {
        format!("[{} r={}] POST {}: {msg}", self.meta.tag, self.meta.max_retries, self.url)
    }
}

fn notify_one<T: Notifier>(channel: &T, msg: &str) {
    println!("static  -> {}", channel.alert(msg));
}

fn broadcast(channels: &[&dyn Notifier], msg: &str) {
    for ch in channels {
        println!("dynamic -> {}", ch.alert(msg));
    }
}
// ANCHOR_END: open_trait

fn main() {
    let payments = [
        PaymentMethod::Cash,
        PaymentMethod::Card { last4: 4242 },
        PaymentMethod::Wallet { provider: "Alipay" },
    ];
    println!("size of PaymentMethod = {} bytes (stack-inlined)", size_of::<PaymentMethod>());
    for p in &payments {
        println!("{}", p.pay(1500));
    }

    let email = EmailNotifier {
        meta: ChannelMeta { tag: "ops", max_retries: 2 },
        addr: "ops@example.com",
    };
    let hook = WebhookNotifier {
        meta: ChannelMeta { tag: "sec", max_retries: 3 },
        url: "https://hooks.internal/alert",
    };
    notify_one(&email, "cpu high");
    broadcast(&[&email, &hook], "deploy finished");
}
