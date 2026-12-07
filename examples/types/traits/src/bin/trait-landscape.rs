use std::collections::HashMap;

// ANCHOR: derive_kit
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct EndpointId(u16);
// ANCHOR_END: derive_kit

fn main() {
    let primary = EndpointId(1);
    let backup = primary;

    let mut routes = HashMap::new();
    routes.insert(primary, "10.0.0.1:8080");

    println!(
        "debug={:?}, same={}, route={:?}",
        backup,
        primary == backup,
        routes.get(&EndpointId(1))
    );
    let nan = f64::NAN;
    println!("nan_eq={}", nan == nan);
}
