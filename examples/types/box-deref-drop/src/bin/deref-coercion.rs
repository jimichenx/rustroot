use std::path::Path;

// ANCHOR: coercion_demo
fn greet(name: &str) {
    println!("Hello, {name}");
}

fn sum_slice(nums: &[i32]) -> i32 {
    nums.iter().sum()
}
// ANCHOR_END: coercion_demo

// ANCHOR: as_ref_demo
fn print_extension<P: AsRef<Path>>(path: P) {
    let p: &Path = path.as_ref();
    println!("extension = {:?}", p.extension());
}
// ANCHOR_END: as_ref_demo

fn main() {
    let boxed_name: Box<String> = Box::new(String::from("RustRoot"));
    greet(&boxed_name);

    let mut numbers: Vec<i32> = vec![10, 20, 30];
    let slice_view: &[i32] = &mut numbers;
    println!("sum_slice = {}", sum_slice(slice_view));

    println!("is_ascii = {}", boxed_name.is_ascii());

    print_extension("config/app.toml");
    print_extension(String::from("src/main.rs"));
}
