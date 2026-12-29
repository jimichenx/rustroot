// ANCHOR: business_logic
/// Computes net settlement amount in cents after deducting fee_bps.
///
/// ```
/// let net = settle_amount(1000, 30).unwrap();
/// assert_eq!(net, 970);
/// ```
pub fn settle_amount(gross_cents: u64, fee_bps: u64) -> Result<u64, &'static str> {
    if gross_cents == 0 {
        return Err("gross_cents cannot be 0");
    }
    let fee = compute_internal_fee(gross_cents, fee_bps);
    Ok(gross_cents - fee)
}

fn compute_internal_fee(gross_cents: u64, fee_bps: u64) -> u64 {
    assert!(fee_bps <= 10_000, "fee_bps cannot exceed 10000");
    (gross_cents * fee_bps) / 10_000
}
// ANCHOR_END: business_logic

// ANCHOR: unit_tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_private_fee_calculation() {
        assert_eq!(compute_internal_fee(10_000, 25), 25);
        assert_eq!(compute_internal_fee(500, 0), 0);
    }

    #[test]
    fn test_settle_amount_ok() -> Result<(), &'static str> {
        let net = settle_amount(10_000, 25)?;
        assert_eq!(net, 9_975);
        Ok(())
    }

    #[test]
    #[should_panic(expected = "fee_bps cannot exceed 10000")]
    fn test_excessive_fee_panics() {
        compute_internal_fee(1_000, 15_000);
    }
}
// ANCHOR_END: unit_tests

fn main() {
    let net = settle_amount(10_000, 25).unwrap();
    println!("settled: gross=10000, net={net}");
    println!("run `cargo test --bin testing-system` to execute unit tests");
}
