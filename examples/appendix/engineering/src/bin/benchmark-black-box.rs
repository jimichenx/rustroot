use std::hint::black_box;
use std::time::Instant;

// ANCHOR: black_box_demo
fn sum_iter(nums: &[u64]) -> u64 {
    nums.iter()
        .copied()
        .filter(|&x| x % 2 == 0)
        .map(|x| x.wrapping_mul(3))
        .sum()
}

fn sum_loop(nums: &[u64]) -> u64 {
    let mut acc = 0u64;
    for &x in nums {
        if x % 2 == 0 {
            acc = acc.wrapping_add(x.wrapping_mul(3));
        }
    }
    acc
}

fn main() {
    let data: Vec<u64> = (0..10_000).collect();

    let t1 = Instant::now();
    let r1 = black_box(sum_iter(black_box(data.as_slice())));
    let d1 = t1.elapsed();

    let t2 = Instant::now();
    let r2 = black_box(sum_loop(black_box(data.as_slice())));
    let d2 = t2.elapsed();

    assert_eq!(r1, r2);
    println!("same result = {r1}, single-shot iter={d1:?}, loop={d2:?}");
}
// ANCHOR_END: black_box_demo
