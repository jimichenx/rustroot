// Expect: E0107
use std::mem::size_of;

struct Pair<T> {
    first: T,
    second: T,
}

enum Maybe<T> {
    Nothing,
    Just(T),
}

fn first_item<T>(pair: Pair<T>) -> T {
    pair.first
}

impl<T> Pair<T> {
    fn into_swapped(self) -> Pair<T> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }
}

fn main() {
    let bytes = Pair { first: 1u8, second: 2u8 }.into_swapped();
    let texts = Pair {
        first: String::from("rust"),
        second: String::from("root"),
    };
    let _picked = Maybe::Just(first_item(bytes));
    let _empty: Maybe<u8> = Maybe::Nothing;

    println!(
        "Pair<u8>: {}B, Pair<String>: {}B",
        size_of::<Pair<u8>>(),
        size_of::<Pair<String>>(),
    );
    println!("texts.first = {}", texts.first);
    // let _bad: Pair = Pair { first: 1, second: 2 };
}
