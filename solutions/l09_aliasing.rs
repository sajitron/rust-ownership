// SOLUTION 9 — E0502 (names borrowed as immutable by `first`, then push needs W)
fn main() {
    // (a) reorder: finish with `first` before the push
    let mut names = vec![String::from("Ada"), String::from("Grace")];
    let first = &names[0];
    println!("first = {first}");
    names.push(String::from("Linus"));

    // (b) copy out an owned String; no borrow remains
    let mut names2 = vec![String::from("Ada"), String::from("Grace")];
    let first2 = names2[0].clone();
    names2.push(String::from("Linus"));
    println!("first2 = {first2}");

    // (c) push first, borrow after
    let mut names3 = vec![String::from("Ada"), String::from("Grace")];
    names3.push(String::from("Linus"));
    let first3 = &names3[0];
    println!("first3 = {first3}");

    // Part 2 fixed: loop over indices, not over a borrow of the whole list
    // (the broken `for item in &list { list.push(...) }` is E0502 too)
    let mut list = vec![String::from("a"), String::from("b")];
    for i in 0..list.len() {
        let copy = list[i].clone();
        list.push(copy);
    }
    println!("doubled: {}", list.join(","));
}
