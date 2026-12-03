// ═══════════════════════════════════════════════════════════════
// LESSON 8 — FIXING: "NOT ENOUGH PERMISSIONS"   ⏱ ~15 min  📖 Book 4.3
// ═══════════════════════════════════════════════════════════════
//
// IDEA
//   A very common mistake: you receive &T (read-only) and try to change it.
//   There are always several fixes — pick the one with the best
//   trade-off. This lesson makes you build all four and compare.
//
// STATUS: ❌ does not compile yet.
//   Run:  cargo run --bin l08_not_enough_permissions
//
// THE SCENARIO
//   stringify_name_with_title should turn ["Ferris", "Jr."] into
//   "Ferris Jr. Esq." — WITHOUT surprising the caller.
//
// YOUR TURN
//   1. RUN. Error code: ______   Which permission is missing? ______
//   2. FIX A — "ask for write access": take `&mut Vec<String>`.
//      (You'll also need `let mut name` and `&mut name` in main.)
//      Side effect to notice: after the call, `name` in main has an
//      extra "Esq." in it. Surprise! Is that what a caller expects?
//   3. FIX B — "take ownership": take `mut name: Vec<String>`.
//      Side effect: main can't use `name` afterwards.
//   4. FIX C — "work on a copy": keep &Vec<String>, but start with
//      `let mut copy = name.clone();` and push to the copy.
//      Side effect: allocates a whole second Vec just to add one word.
//   5. FIX D — "don't mutate the input at all" (the best one here):
//      let mut full = name.join(" ");  full.push_str(" Esq.");  full
//      No mutation of the input, one allocation, caller untouched.
//
//   Keep all four as separate functions (stringify_a, _b, _c, _d) and
//   call each from main so you can see the difference in behaviour.
//
// ✅ DONE WHEN: you can say, for each fix, who pays (caller? allocator?
//   nobody?) and why D wins for this function.

fn stringify_name_with_title(name: &Vec<String>) -> String {
    name.push(String::from("Esq."));
    let full = name.join(" ");
    full
}

fn main() {
    let name = vec![String::from("Ferris"), String::from("Jr.")];
    println!("{}", stringify_name_with_title(&name));
    println!("name is still: {}", name.join(" "));
}
