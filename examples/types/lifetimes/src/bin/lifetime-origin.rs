// Expect: E0597

fn main() {
    // ANCHOR: distinct_scopes
    let outer_val = 10;
    let r_outer: &i32 = &outer_val;

    {
        let inner_val = 20;
        let r_inner: &i32 = &inner_val;
        println!("r_inner = {r_inner}");
    }

    println!("r_outer = {r_outer}");
    // ANCHOR_END: distinct_scopes

    // let dangling: &i32;
    // {
    //     let inner_val = 20;
    //     dangling = &inner_val; // error[E0597]: `inner_val` does not live long enough
    // }
    // println!("{dangling}");

    // ANCHOR: nll_scores
    let mut scores = vec![10, 20, 30];
    let first_view: &i32 = &scores[0];
    println!("first score = {first_view}");

    scores.push(40);
    println!("updated scores = {scores:?}");
    // ANCHOR_END: nll_scores
}
