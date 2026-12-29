// Expect: E0599, E0382 (when uncommenting invalid calls in main)
use std::marker::PhantomData;

// ANCHOR: state_defs
pub struct Disconnected;
pub struct Connected;
pub struct Authenticated;

pub struct DbClient<State> {
    endpoint: String,
    _state: PhantomData<State>,
}
// ANCHOR_END: state_defs

// ANCHOR: typestate_impls
impl DbClient<Disconnected> {
    pub fn new(endpoint: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
            _state: PhantomData,
        }
    }

    pub fn connect(self) -> DbClient<Connected> {
        println!("[1/3] TCP connected -> {}", self.endpoint);
        DbClient {
            endpoint: self.endpoint,
            _state: PhantomData,
        }
    }
}

impl DbClient<Connected> {
    pub fn authenticate(self, token: &str) -> Result<DbClient<Authenticated>, &'static str> {
        if token.is_empty() {
            return Err("empty auth token");
        }
        println!("[2/3] Authenticated -> Ready for queries");
        Ok(DbClient {
            endpoint: self.endpoint,
            _state: PhantomData,
        })
    }
}

impl DbClient<Authenticated> {
    pub fn execute_query(&self, sql: &str) -> String {
        format!("[{}] `{sql}` -> 3 rows", self.endpoint)
    }

    pub fn close(self) {
        println!("[3/3] Connection closed cleanly");
    }
}
// ANCHOR_END: typestate_impls

fn main() {
    assert_eq!(
        std::mem::size_of::<DbClient<Disconnected>>(),
        std::mem::size_of::<String>()
    );

    let raw = DbClient::<Disconnected>::new("postgres://127.0.0.1:5432");
    // raw.execute_query("SELECT 1"); // E0599

    let connected = raw.connect();
    let authed = connected.authenticate("secret-token").unwrap();

    println!("{}", authed.execute_query("SELECT id, email FROM accounts"));
    authed.close();
    // authed.execute_query("SELECT 1"); // E0382
}
