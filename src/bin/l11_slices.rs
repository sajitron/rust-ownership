// ═══════════════════════════════════════════════════════════════
// LESSON 11 — SLICES: BORROWED VIEWS        ⏱ ~15 min  📖 Book 4.4
// ═══════════════════════════════════════════════════════════════
//
// IDEA
//   A slice (&str, &[i32]) is a reference to a PART of something. It
//   borrows from the owner, so all the same rules apply: while the slice
//   is alive, the owner can't be mutated. That is exactly what makes
//   slices safe where plain indices are not.
//
// STATUS: ✅ compiles, but contains a BUG that the compiler can't see.
//   Run:  cargo run --bin l11_slices
//
// PART 1 — SEE THE BUG
//   Run it. `word` says the first word ends at index 5, but `s` is now
//   empty. The index is a stale number with no link to the string.
//
// PART 2 — LET THE COMPILER CATCH IT
//   1. Change first_word to return a slice:  fn first_word(s: &String) -> &str
//      Inside, return  &s[0..i]  instead of i, and  &s[..]  at the end.
//   2. Update main: `word` is now a &str. RUN. New error! Code: ______
//      The slice borrows `s`, so s.clear() (needs W) is blocked.
//      That error IS the bug being caught.
//   3. Fix main so it compiles: print `word` BEFORE s.clear().
//
// PART 3 — MAKE IT FLEXIBLE
//   Change the parameter to  s: &str.  Now it accepts BOTH of these;
//   add both calls to main:
//        first_word(&s)             // &String auto-converts to &str
//        first_word("hello world")  // string literals ARE &str
//
// PART 4 — ARRAY SLICES
//   Write  fn sum(nums: &[i32]) -> i32  using a for loop:
//        for n in nums { total += *n; }      (n is a &i32, hence the *)
//   Call it with  &arr  and with a partial slice  &arr[1..3].
//
// ✅ DONE WHEN: you can explain how a slice turned a runtime bug into a
//   compile-time error, and why &str beats &String as a parameter type.

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

fn sums(nums: &[i32]) -> i32 {
    let mut total = 0;
    for n in nums {
        total += n;
    }
    total
}

fn main() {
    let mut s = String::from("hello world");

    let word = first_word(&s);

    println!("first word {word}");
    s.clear();
    println!("s is now '{s}");
    println!("literal: {}", first_word("hello world"));

    let arr = [1, 2, 3, 4, 5];
    println!(
        "sum all = {}, sum middle = {}",
        sums(&arr),
        sums(&arr[1..3])
    );
}
