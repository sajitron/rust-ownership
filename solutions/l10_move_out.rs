// SOLUTION 10 — E0507: cannot move out of `*first_ref` behind a shared reference
// (*first_ref has R but not O; moving needs O)
fn main() {
    // (a) keep using the reference
    let v = vec![String::from("Ada"), String::from("Grace")];
    let first_ref: &String = &v[0];
    println!("a) {first_ref}");

    // (b) deep copy — v stays intact
    let owned: String = first_ref.clone();
    println!("b) {owned}, v still has {} items", v.len());

    // (c) really take it out of the Vec (needs `mut`; Vec shrinks, no hole)
    let mut w = vec![String::from("Ada"), String::from("Grace")];
    let taken: String = w.remove(0);
    println!("c) {taken}, w now has {} item(s)", w.len());

    // Part 2: `let s = v[0];` is E0507 for Vec<String>...
    // ...but works for Vec<i32>, because i32 is Copy: copying needs only R.
    let nums = vec![10, 20, 30];
    let n = nums[0];
    println!("n = {n}, nums still has {} items", nums.len());
}
