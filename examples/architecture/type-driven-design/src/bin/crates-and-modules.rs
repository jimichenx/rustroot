// Expect: E0451 (when uncommenting direct struct literal construction outside billing)

// ANCHOR: mod_tree_and_boundary
mod billing {
    pub struct PaymentOrder {
        pub order_id: u64,
        amount_cents: u64,
    }

    impl PaymentOrder {
        pub fn try_new(order_id: u64, amount_cents: u64) -> Result<Self, &'static str> {
            if amount_cents == 0 {
                return Err("amount_cents must be greater than 0");
            }
            Ok(Self {
                order_id,
                amount_cents,
            })
        }

        pub fn amount_cents(&self) -> u64 {
            self.amount_cents
        }
    }

    pub(crate) fn format_internal_receipt(order: &PaymentOrder) -> String {
        format!("internal receipt [order #{}]: {} cents", order.order_id, order.amount_cents)
    }

    pub mod audit {
        use super::PaymentOrder;

        pub fn is_high_value(order: &PaymentOrder) -> bool {
            order.amount_cents >= 100_000
        }
    }
}
// ANCHOR_END: mod_tree_and_boundary

// ANCHOR: pub_use_facade
pub use billing::PaymentOrder;
pub use billing::audit::is_high_value;
// ANCHOR_END: pub_use_facade

fn main() {
    let order = PaymentOrder::try_new(1001, 250_000).unwrap();

    println!(
        "order #{} created, amount = {} cents, high_value = {}",
        order.order_id,
        order.amount_cents(),
        is_high_value(&order),
    );

    println!("{}", billing::format_internal_receipt(&order));

    /*
    let illegal_order = PaymentOrder {
        order_id: 1002,
        amount_cents: 0,
    }; // E0451: field `amount_cents` of struct `billing::PaymentOrder` is private
    */
}
