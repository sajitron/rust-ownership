// ═══════════════════════════════════════════════════════════════
// LESSON 5 — MUTABLE REFERENCES (&mut T)   ⏱ ~15 min  📖 Book 4.2
// ═══════════════════════════════════════════════════════════════
//
// IDEA
//   &mut T = "I need to CHANGE this, temporarily". It is a WRITE LOCK:
//   exactly ONE &mut at a time, and while it lives nobody else —
//   not even the owner — may read the data.
//   Rule:  many readers  XOR  one writer.
//
// STATUS: ❌ does not compile yet.
//   Run:  cargo run --bin l05_mut_refs
//
// PART 1 — FOLLOW THE COMPILER (it fixes this one error at a time)
//   Run it. Fix ONLY what the first error says, then run again.
//   You'll go through three different errors. Note the error code of each:
//     1st: ______   2nd: ______   3rd: ______
//   (Hint: the three fixes are `&mut String`, `&mut name`, `let mut name`.)
//
// PART 2 — BREAK IT ON PURPOSE (after Part 1 works)
//   Predict, uncomment ONE experiment at a time, run, re-comment.
//     X1  two &mut at once                    error code: ______
//     X2  a & reader plus a &mut writer       error code: ______
//     X3  two &mut, one AFTER the other       compiles? ______  (why?)
//     X4  owner peeks while &mut is alive     error code: ______
//
// ✅ DONE WHEN: you can say "many readers XOR one writer" and point at
//   which experiment demonstrates each half.

fn add_exclaim(s: &String) {
    let mut s_copy = s.clone();
    s_copy.push_str("!");
    println!("The updated string is {s_copy}")
}

fn main() {
    let mut name = String::from("Ferris");
    add_exclaim(&name);
    println!("{name}");

    // ── PART 2 experiments (each assumes `name` is `let mut`) ──

    // X1
    // let r1 = &mut name;
    // r1.push_str("a");
    // println!("The updated value is {r1}")

    // X2
    // let r1 = &name;
    // let r2 = &mut name;
    // println!("{r1}");
    // r2.push_str("x");

    // X3
    // let r1 = &mut name;
    // r1.push_str("a");
    // let r2 = &mut name;
    // r2.push_str("b");
    // println!("{name}");

    // X4
    let r = &mut name;
    r.push_str("x");
    println!("{name}");
}
