// SOLUTION 2 — three ways to keep using `name`
fn takes_ownership(s: String) {
    println!("inside: {s}");
}

fn takes_and_gives_back(s: String) -> String {
    println!("inside (ping-pong): {s}");
    s
}

fn just_looks(s: &String) {
    println!("inside (borrow): {s}");
}

fn length_and_back(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}

fn main() {
    // (a) clone: costs an allocation
    let a = String::from("a");
    takes_ownership(a.clone());
    println!("a still here: {a}");

    // (b) ping-pong: free, but awkward
    let b = String::from("b");
    let b = takes_and_gives_back(b);
    println!("b still here: {b}");

    // (c) borrow: free AND clean  <- the normal Rust answer
    let c = String::from("c");
    just_looks(&c);
    println!("c still here: {c}");

    // bonus: ping-pong with two results gets ugly fast
    let d = String::from("dddd");
    let (d, len) = length_and_back(d);
    println!("{d} has length {len}");
}

// Ranking: (c) borrow is cheapest and keeps the call site simplest.
// (a) allocates; (b) forces every function to return what it was given.
