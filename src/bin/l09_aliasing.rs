// ═══════════════════════════════════════════════════════════════
// LESSON 9 — FIXING: "ALIASING AND MUTATING"   ⏱ ~15 min  📖 Book 4.3
// ═══════════════════════════════════════════════════════════════
//
// IDEA
//   You hold a reference INTO a collection, then change the collection.
//   Danger: push() may reallocate the Vec's memory, leaving your old
//   reference pointing at freed memory. (Same bug family as C++ iterator
//   invalidation, or holding an old slice in Go after append reallocates.)
//   Rust stops this at compile time: a reference into the Vec means the Vec
//   has no W permission until you're done with that reference.
//
// STATUS: ❌ does not compile yet.
//   Run:  cargo run --bin l09_aliasing
//
// PART 1
//   1. RUN. Error code: E0502   Point at the three lines it highlights:
//      (borrow starts / mutation attempted / borrow used later).
//   2. Fix it THREE ways:
//        (a) reorder: finish using `first` BEFORE the push
//        (b) copy out:  let first = names[0].clone();   (an owned String!)
//        (c) push FIRST, then borrow
//      For each, say which permission came back, and when.
//
// PART 2 — THE LOOP VERSION (uncomment after Part 1)
//   `for item in &list` borrows the whole list for the entire loop.
//   Pushing inside it is the same disease. Predict the error code: E0502
//   Fix it by looping over INDICES instead:
//        for i in 0..list.len() { let copy = list[i].clone(); list.push(copy); }
//   (`0..list.len()` is computed once at the start, so no infinite loop.)
//   Print the list after to verify it doubled.
//
// ✅ DONE WHEN: you can explain why "I'm only reading first, and push
//   doesn't touch first" is NOT a valid argument to the compiler.

fn main() {
    let mut names = vec![String::from("Ada"), String::from("Grace")];

    let first = names[0].clone();
    names.push(String::from("Linus"));
    println!("first = {first}");

    // ── PART 2 ──
    let mut list = vec![String::from("a"), String::from("b")];
    for i in 0..list.len() {
        let copy = list[i].clone();
        list.push(copy);
    }
    println!("doubled: {}", list.join(","));
}
