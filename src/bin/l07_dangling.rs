// ═══════════════════════════════════════════════════════════════
// LESSON 7 — DANGLING REFERENCES            ⏱ ~12 min  📖 Book 4.2 / 4.3
// ═══════════════════════════════════════════════════════════════
//
// IDEA
//   A reference must never outlive the thing it points to. A local
//   variable dies when its function ends, so you can't hand out a
//   reference to it. (In C this is a "return pointer to stack" bug.
//   In Rust it's a compile error instead of a 3am segfault.)
//
// STATUS: ❌ does not compile yet.
//   Run:  cargo run --bin l07_dangling
//
// PART 1 — FIX THE FUNCTION
//   1. PREDICT, RUN, read the error. Look for the line:
//        "this function's return type contains a borrowed value,
//         but there is no value for it to be borrowed from"
//      (It mentions `lifetime specifier` — ignore that for now; chapter 10.)
//   2. Fix it by making make_greeting RETURN THE STRING ITSELF (ownership
//      moves out to the caller — that's allowed and free).
//
// PART 2 — THE SCOPE VERSION (uncomment after Part 1 works)
//   Predict the error code: ______   Then fix it by moving the println!
//   so it runs while x is still alive.
//
// PART 3 — WHEN ARE REFERENCE RETURNS FINE?  (uncomment after Part 2)
//   `pick_first` returns a reference BUT has something to borrow from
//   (its argument). That compiles. `longer` has TWO arguments to borrow
//   from, and the compiler can't tell which one you mean → error.
//   Don't fix `longer` with lifetimes (not yet!). Instead, change it to
//   return an owned String (use .clone()). Real fix comes in chapter 10.
//
// ✅ DONE WHEN: you can say "a returned reference needs a source that
//   outlives the function call" in your own words.

fn make_greeting() -> String {
    let s = String::from("hello");
    s
}

fn main() {
    let g = make_greeting();
    println!("{g}");

    // ── PART 2 ──
    let r;
    {
        let x = String::from("inner");
        r = &x;
        println!("{r}");
    }

    let a = String::from("short");
    let b = String::from("longer");

    println!("{} / {}", pick_first(&a), longer(&a, &b));
}

// ── PART 3 ──
fn pick_first(a: &String) -> &String {
    a
}

fn longer(a: &String, b: &String) -> String {
    if a.len() > b.len() {
        a.clone()
    } else {
        b.clone()
    }
}
