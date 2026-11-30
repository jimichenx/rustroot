use std::num::ParseIntError;

// ANCHOR: parse_pair
fn parse_pair(a: &str, b: &str) -> Result<(u16, u16), ParseIntError> {
    let x = a.parse::<u16>()?;
    let y = b.parse::<u16>()?;
    Ok((x, y))
}
// ANCHOR_END: parse_pair

struct Profile {
    city: Option<String>,
}

struct User {
    profile: Option<Profile>,
}

// ANCHOR: user_city
fn user_city(user: &User) -> Option<&String> {
    user.profile.as_ref()?.city.as_ref()
}
// ANCHOR_END: user_city

fn main() {
    println!("{:?}", parse_pair("80", "443"));
    println!("{:?}", parse_pair("80", "http"));

    let u = User {
        profile: Some(Profile {
            city: Some(String::from("Shanghai")),
        }),
    };
    println!("city = {:?}", user_city(&u));
}
