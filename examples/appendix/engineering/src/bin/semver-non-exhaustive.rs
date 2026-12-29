// ANCHOR: non_exhaustive_and_traits
#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum ApiError {
    Timeout,
    InvalidHeader,
}

#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub host: String,
    pub timeout_ms: u64,
}

impl Config {
    pub fn new(host: impl Into<String>) -> Self {
        Self {
            host: host.into(),
            timeout_ms: 3_000,
        }
    }

    pub fn timeout_ms(mut self, ms: u64) -> Self {
        self.timeout_ms = ms;
        self
    }
}

const _: () = {
    fn assert_send_sync<T: Send + Sync>() {}
    let _ = assert_send_sync::<Config>;
    let _ = assert_send_sync::<ApiError>;
};

fn main() {
    let cfg = Config::new("127.0.0.1").timeout_ms(5_000);
    let err = ApiError::Timeout;
    println!("config={}:{}ms, err={err:?}", cfg.host, cfg.timeout_ms);
}
// ANCHOR_END: non_exhaustive_and_traits
