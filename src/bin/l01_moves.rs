// ═══════════════════════════════════════════════════════════════
// LESSON 1 — MOVES                         ⏱ ~8 min   📖 Book 4.1
// ═══════════════════════════════════════════════════════════════
//
// IDEA
//   A String owns a chunk of heap memory. Exactly ONE variable owns it.
//   `let s2 = s1;` does NOT copy the text — it MOVES ownership to s2.
//   s1 is now dead. (Think: handing over the only key.)
//
// STATUS: ❌ does not compile yet.
//   Run:  cargo run --bin l01_moves
//
// YOUR TURN
//   1. PREDICT: which line will the compiler complain about?  Line: ____
//   2. RUN it. Read the error top to bottom. Find the three clues:
//        "value moved here"  /  "value borrowed here after move"  /  the help text
//   3. FIX it three different ways (do one, run, undo, try the next):
//        (a) deep copy with .clone()
//        (b) stop using s1 after the move (delete or reorder a line)
//        (c) borrow instead of move:  let s2 = &s1;   (preview of lesson 4)
//   4. Explain in a comment below, in ONE sentence, why the compiler
//      refuses to let s1 and s2 both own the String.
//      (Hint: who frees the memory when both go out of scope?)
//
// ✅ DONE WHEN: you can fix it all three ways without peeking.

fn main() {
    let s1 = String::from("hello");
    let s2 = &s1;

    println!("s1 = {s1}");
    println!("s2 = {s2}");
}

// My one-sentence explanation:
// It is impossible to use a variable after its value has been moved to another variable
