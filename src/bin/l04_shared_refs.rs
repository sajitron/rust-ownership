// ═══════════════════════════════════════════════════════════════
// LESSON 4 — SHARED REFERENCES (&T)        ⏱ ~12 min  📖 Book 4.2
// ═══════════════════════════════════════════════════════════════
//
// IDEA
//   &text means "let me LOOK at text without taking it". The owner keeps
//   ownership. Think of it as a READ LOCK: any number of readers at once,
//   nobody can write or move the data while a reader is active.
//   (Same idea as a RwLock — but checked at COMPILE time, zero runtime cost.)
//
// STATUS: ✅ compiles as-is. Then you break it on purpose, 3 times.
//   Run:  cargo run --bin l04_shared_refs
//
// YOUR TURN — one experiment at a time. PREDICT, uncomment, run, re-comment.
//
//   🧪 A  Many readers are fine.         (should compile)
//   🧪 B  A reader can't write.          Predict the error code: ______
//   🧪 C  You can't give away something that's being read.  Code: ______
//
// THEN BUILD (task D): write   fn is_long(s: &String) -> bool
//   that returns true when s.len() > 10. Call it twice on the same
//   variable and print the variable afterwards to prove you still own it.
//
// ✅ DONE WHEN: you can explain, without looking, why B and C fail.

fn print_len(s: &String) {
    println!("'{s}' is {} bytes long", s.len());

    // 🧪 B: uncomment the next line.
    // s.push_str("!");
}

fn is_long(s: &String) -> bool {
    if s.len() > 10 {
        return true;
    }

    return false;
}

fn main() {
    let text = String::from("borrow me");

    print_len(&text);
    print_len(&text);
    println!("still mine: {text}");

    // 🧪 A
    // let r1 = &text;
    // let r2 = &text;
    // let r3 = &text;
    // println!("{r1} {r2} {r3}");

    // 🧪 C
    // let r = &text;
    // let moved = text;
    // println!("{r}");

    // 🛠 D — your is_long function goes above main; call it here:
    let rd = is_long(&text);
    println!("is it long? {rd}");
    println!("is it long? {rd}");
    println!("the text is {text}")
}
