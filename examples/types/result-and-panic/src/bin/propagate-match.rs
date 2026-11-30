use std::num::ParseIntError;

fn parse_pair(a: &str, b: &str) -> Result<(u16, u16), ParseIntError> {
    let x = match a.parse::<u16>() {
        Ok(n) => n,
        Err(e) => return Err(e),
    };
    let y = match b.parse::<u16>() {
        Ok(n) => n,
        Err(e) => return Err(e),
    };
    Ok((x, y))
}

fn main() {
    println!("{:?}", parse_pair("80", "443"));
    println!("{:?}", parse_pair("80", "http"));
}
