fn rect_area((w, h): (u32, u32)) -> u32 {
    w * h
}

fn main() {
    let size = (4, 5);
    println!("area = {}", rect_area(size));

    let ports = [8080, 9090];
    for (idx, port) in ports.iter().enumerate() {
        println!("#{idx}: {port}");
    }

    let mut stack = vec!["parse", "check", "codegen"];
    while let Some(step) = stack.pop() {
        println!("pop: {step}");
    }
}
