use std::mem;

// ANCHOR: port_try_from
#[derive(Debug, Clone, Copy)]
struct Port(u16);

#[derive(Debug)]
struct InvalidPort;

impl TryFrom<u32> for Port {
    type Error = InvalidPort;

    fn try_from(raw: u32) -> Result<Self, Self::Error> {
        if (1..=65535).contains(&raw) {
            Ok(Port(raw as u16))
        } else {
            Err(InvalidPort)
        }
    }
}

impl From<Port> for u16 {
    fn from(port: Port) -> Self {
        port.0
    }
}
// ANCHOR_END: port_try_from

// ANCHOR: owned_and_default
impl Default for Port {
    fn default() -> Self {
        Port(8080)
    }
}

struct ServerConfig {
    host: String,
    port: Port,
    max_conns: u32,
}

impl Default for ServerConfig {
    fn default() -> Self {
        ServerConfig {
            host: "127.0.0.1".to_owned(),
            port: Port::default(),
            max_conns: 1024,
        }
    }
}

fn flush_buffer(buf: &mut String) -> Vec<u8> {
    let taken: String = mem::take(buf);
    taken.into_bytes()
}
// ANCHOR_END: owned_and_default

fn main() {
    let parsed: Result<Port, _> = 9000u32.try_into();
    println!("try_from: ok={parsed:?}, err={:?}", Port::try_from(0));

    let fallback = None::<Port>.unwrap_or_default();
    let cfg = ServerConfig {
        host: "0.0.0.0".to_owned(),
        ..Default::default()
    };
    println!(
        "cfg = {}:{}, max_conns={}, fallback={}",
        cfg.host,
        u16::from(cfg.port),
        cfg.max_conns,
        u16::from(fallback),
    );

    let mut pending = String::from("PING");
    let peek_slice: &[u8] = pending.as_bytes();
    println!("as_bytes len = {}", peek_slice.len());

    let wire_bytes: Vec<u8> = flush_buffer(&mut pending);
    println!("into_bytes = {:?}, after take len = {}", wire_bytes, pending.len());
}
