// SOLUTION 11 — the slice version. With `s.clear()` BEFORE the println the
// compiler says E0502 (clear needs W; `word` still borrows s). That error is the bug caught.
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

fn sum(nums: &[i32]) -> i32 {
    let mut total = 0;
    for n in nums {
        total += *n;
    }
    total
}

fn main() {
    let mut s = String::from("hello world");

    let word = first_word(&s);
    println!("first word: {word}");

    s.clear(); // fine: `word` is no longer used after this point
    println!("s is now '{s}'");

    println!("literal: {}", first_word("hello world"));

    let arr = [1, 2, 3, 4, 5];
    println!("sum all = {}, sum middle = {}", sum(&arr), sum(&arr[1..3]));
}
