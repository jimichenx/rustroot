struct Profile {
    port: Option<u16>,
    badge: Option<String>,
}

impl Profile {
    fn claim_badge(&mut self) -> Option<String> {
        self.badge.take()
    }
}

fn serve(host: &str, port: u16) {
    println!("serving {host}:{port}");
}

fn main() {
    let raw_host: Option<&str> = Some("127.0.0.1");
    let mut profile = Profile {
        port: None,
        badge: Some(String::from("founder")),
    };

    let Some(host) = raw_host else { return; };
    let port = profile.port.unwrap_or(8080);
    serve(host, port);

    let fallback = String::from("member");
    let peek: &String = profile.badge.as_ref().unwrap_or(&fallback);
    println!("peek = {peek}");

    let claimed = profile.claim_badge();
    println!("claimed = {claimed:?}, remaining = {:?}", profile.badge);
}
