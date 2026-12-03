// ═══════════════════════════════════════════════════════════════
// LESSON 6 — THE PERMISSION TRACE (R / W / O)   ⏱ ~15 min  📖 Book 4.2
// ═══════════════════════════════════════════════════════════════
//
// IDEA
//   Every borrow-checker error is really "you tried to do X but you don't
//   have the permission for X right now". Three permissions:
//        R = read (copy)     W = write (mutate)     O = own (move / drop)
//
//   `let x`      → x has R O          `let mut x`  → x has R W O
//   Creating  &x      → x LOSES W and O (keeps R)   until the ref's last use
//   Creating  &mut x  → x LOSES R, W and O (all!)   until the ref's last use
//   The reference r holds R O (+ W only if declared mut); *r has R for &,
//   R and W for &mut.   A reference is "alive" from creation to LAST USE.
//
// STATUS: ✅ compiles as-is. This is a paper-and-pencil lesson, then a
//   compiler check of your answers.
//   Run:  cargo run --bin l06_permissions
//
// YOUR TURN
//   1. For each POINT below, fill in the blanks with a subset of R W O
//      (write "none" if it has nothing).  Do it BEFORE touching probes.
//   2. Then test your answers: each PROBE is a line that needs a specific
//      permission. Uncomment ONE probe at a time. If you filled in the
//      table right, you can predict exactly which probes fail.
//   3. Compare with solutions/l06_permissions.rs only AFTER you've tried.
//
// ✅ DONE WHEN: you got all POINTs right, and can explain why POINT 3 has
//   its permissions back even though `first` is still in scope.

fn main() {
    // ── PART 1: let vs let mut ──────────────────────────────────
    let a = String::from("a"); //  a has: ___
    let mut b = String::from("b"); //  b has: ___

    // PROBE 1a: a.push_str("x");     needs W on a  → predict: ____
    b.push_str("x"); //                needs W on b  → fine

    // ── PART 2: borrowing a Vec ─────────────────────────────────
    let mut v = vec![1, 2, 3];
    //  POINT 1:   v has ___

    let first = &v[0];
    //  POINT 2:   v has ___    first has ___    *first has ___

    // PROBE 2a: v.push(4);              needs W on v      → predict: ____
    // PROBE 2b: let stolen = v;         needs O on v      → predict: ____
    // PROBE 2c: println!("{}", v[1]);   needs only R on v → predict: ____

    println!("first = {first}"); //       <- last use of `first`

    //  POINT 3:   v has ___     (is `first` still alive here?)

    v.push(4); //                         fine again!

    let m = &mut v;
    //  POINT 4:   v has ___    m has ___    *m has ___

    // PROBE 4a: println!("{}", v.len());   needs R on v  → predict: ____
    m.push(5); //                          <- last use of `m`

    //  POINT 5:   v has ___

    println!("v has {} items", v.len());

    // ── PART 3: the star ────────────────────────────────────────
    let mut x = 10;
    let r = &mut x;
    *r += 1; //       *r has W, so writing through it is allowed
    // PROBE 3a: r += 1;    (what is `r`, really? a number or a pointer?)  predict: ____
    println!("x = {x}");

    // Unused-variable warnings are expected. Ignore them.
    let _ = a;
}
