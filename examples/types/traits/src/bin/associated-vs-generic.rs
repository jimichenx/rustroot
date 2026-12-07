// Expect: E0283, E0119
// ANCHOR: generic_trait
trait MyFrom<T> {
    fn my_from(src: T) -> Self;
}

struct Packet {
    len: usize,
}

impl MyFrom<usize> for Packet {
    fn my_from(len: usize) -> Self {
        Packet { len }
    }
}

impl MyFrom<&str> for Packet {
    fn my_from(text: &str) -> Self {
        Packet { len: text.len() }
    }
}

fn into_packet<T>(src: T) -> Packet
where
    Packet: MyFrom<T>,
{
    Packet::my_from(src)
}
// ANCHOR_END: generic_trait

struct Counter {
    current: u32,
}

// ANCHOR: bad_iterator
trait BadIterator<Item> {
    fn next_item(&mut self) -> Option<Item>;
}

impl BadIterator<u32> for Counter {
    fn next_item(&mut self) -> Option<u32> {
        self.current += 1;
        Some(self.current)
    }
}

impl BadIterator<String> for Counter {
    fn next_item(&mut self) -> Option<String> {
        None
    }
}

fn log_first_bad<C, Item: std::fmt::Debug>(c: &mut C)
where
    C: BadIterator<Item>,
{
    println!("bad  = {:?}", c.next_item());
}
// ANCHOR_END: bad_iterator

// ANCHOR: assoc_type
trait MyIterator {
    type Item;
    fn next_item(&mut self) -> Option<Self::Item>;
}

impl MyIterator for Counter {
    type Item = u32;

    fn next_item(&mut self) -> Option<u32> {
        self.current += 1;
        Some(self.current)
    }
}

// impl MyIterator for Counter {
//     type Item = String;
//     fn next_item(&mut self) -> Option<String> { None }
// }

fn log_first<C>(c: &mut C)
where
    C: MyIterator,
    C::Item: std::fmt::Debug,
{
    println!("good = {:?}", c.next_item());
}
// ANCHOR_END: assoc_type

fn main() {
    let p1 = into_packet(64usize);
    let p2 = into_packet("hello");
    println!("packets: {}, {}", p1.len, p2.len);

    let mut c = Counter { current: 0 };
    // log_first_bad(&mut c);
    log_first_bad::<_, u32>(&mut c);
    log_first(&mut c);
}
