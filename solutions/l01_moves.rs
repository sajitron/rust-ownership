// SOLUTION 1 — three ways to fix the move
fn main() {
    // (a) deep copy: s1 keeps its own heap data, s2 gets a separate one
    let s1 = String::from("hello");
    let s2 = s1.clone();
    println!("a) s1 = {s1}, s2 = {s2}");

    // (b) stop using s1 after the move
    let t1 = String::from("hello");
    let t2 = t1;
    println!("b) t2 = {t2}");

    // (c) borrow instead of move: u2 is a reference, u1 still owns
    let u1 = String::from("hello");
    let u2 = &u1;
    println!("c) u1 = {u1}, u2 = {u2}");
}

// Why not let both own it? Both would try to free the same heap memory
// when they go out of scope (a double free). One owner => one free.
