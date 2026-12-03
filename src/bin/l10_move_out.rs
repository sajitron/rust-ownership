// ═══════════════════════════════════════════════════════════════
// LESSON 10 — FIXING: "MOVING OUT OF A BORROW"   ⏱ ~12 min  📖 Book 4.3
// ═══════════════════════════════════════════════════════════════
//
// IDEA
//   A reference gives you R (and W if &mut) on the data — never O.
//   Copying a number out through a reference needs only R, so it works.
//   Moving a String out needs O, which a borrower never has: the real
//   owner would be left holding a freed String. Compile error.
//
// STATUS: ❌ does not compile yet.
//   Run:  cargo run --bin l10_move_out
//
// PART 1
//   1. RUN. Error code: ______
//      Read the note: "move occurs because `*first_ref` has type `String`,
//      which does not implement the `Copy` trait".
//   2. Fix it three ways:
//        (a) don't take ownership — just keep using the reference
//        (b) deep copy:  first_ref.clone()
//        (c) really take it out of the Vec:  let mut v...; v.remove(0)
//            (needs `let mut v`; the Vec shrinks — no hole is left behind!)
//      Which one would you use if you still need the Vec intact? ______
//
// PART 2 — THE DIRECT VERSION (uncomment after Part 1)
//   `let s = v[0];` fails too. Predict the code: ______
//   Then change `names` to a Vec<i32> of numbers and watch the very same
//   `let n = v[0];` start working. Why? (Hint: lesson 3.)
//
// ✅ DONE WHEN: you can explain "Copy needs only R, move needs O" and use
//   it to explain why Part 2's two versions behave differently.

fn main() {
    let v = vec![String::from("Ada"), String::from("Grace")];

    let first_ref: &String = &v[0];
    let owned: String = *first_ref;
    println!("owned = {owned}");

    // ── PART 2 ──
    // let s = v[0];
    // println!("{s}");
}
