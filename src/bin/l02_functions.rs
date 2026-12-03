// ═══════════════════════════════════════════════════════════════
// LESSON 2 — OWNERSHIP AND FUNCTIONS       ⏱ ~10 min  📖 Book 4.1
// ═══════════════════════════════════════════════════════════════
//
// IDEA
//   Passing a String to a function is also a MOVE. The function becomes
//   the owner, and when it ends, the String is freed (dropped).
//   Your variable in main is left holding nothing.
//
// STATUS: ❌ does not compile yet.
//   Run:  cargo run --bin l02_functions
//
// YOUR TURN
//   1. PREDICT the error, then RUN to check.
//   2. FIX it three ways, one at a time:
//        (a) clone:   takes_ownership(name.clone());
//        (b) ping-pong: change takes_ownership to RETURN the String,
//            and in main write   let name = takes_ownership(name);
//        (c) borrow: change the parameter to &String and call with &name
//   3. Which of the three is the cheapest? Which changes the function
//      signature? Which keeps the function's contract the simplest?
//      Write your answer at the bottom.
//   4. BONUS — feel the pain of (b): write a function that needs to
//      return BOTH the String and its length, e.g.
//          fn length_and_back(s: String) -> (String, usize)
//      Call it from main and unpack with  let (name, len) = ...;
//      Now imagine doing that for every helper function. That tedium
//      is exactly why references exist (lesson 4).
//
// ✅ DONE WHEN: you can explain why (c) is the "normal" Rust answer.

fn takes_ownership(s: &String) {
    println!("inside the function: {s}");
} // <- `s` goes out of scope here and its heap memory is freed

fn main() {
    let name = String::from("Ferris");
    takes_ownership(&name);
    println!("back in main: {name}");
}

// My ranking of the three fixes:
// C is the most idiomatic way because borrowing is cheap
