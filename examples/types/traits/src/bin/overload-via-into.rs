// ANCHOR: domain_mapping
struct DbUser {
    id: u64,
    username: String,
    password_hash: String,
}

struct UserView {
    id: u64,
    username: String,
}

impl From<DbUser> for UserView {
    fn from(row: DbUser) -> Self {
        UserView {
            id: row.id,
            username: row.username,
        }
    }
}

fn convert_all<T, U: From<T>>(items: Vec<T>) -> Vec<U> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.push(U::from(item));
    }
    out
}
// ANCHOR_END: domain_mapping

// ANCHOR: endpoint_into
struct Endpoint {
    host: String,
    port: u16,
}

impl From<&str> for Endpoint {
    fn from(host: &str) -> Self {
        Endpoint { host: String::from(host), port: 80 }
    }
}

impl From<(&str, u16)> for Endpoint {
    fn from((host, port): (&str, u16)) -> Self {
        Endpoint { host: String::from(host), port }
    }
}

fn connect<T: Into<Endpoint>>(target: T) {
    let ep: Endpoint = target.into();
    println!("connecting to {}:{}", ep.host, ep.port);
}
// ANCHOR_END: endpoint_into

fn main() {
    let rows = vec![
        DbUser {
            id: 1,
            username: String::from("alice"),
            password_hash: String::from("sha256$secret"),
        },
        DbUser {
            id: 2,
            username: String::from("bob"),
            password_hash: String::from("sha256$hidden"),
        },
    ];
    assert!(!rows[0].password_hash.is_empty());

    let views: Vec<UserView> = convert_all(rows);
    for v in &views {
        println!("view #{}: {}", v.id, v.username);
    }

    connect("example.com");
    connect(("127.0.0.1", 8080));
    connect(Endpoint { host: String::from("localhost"), port: 3000 });
}
