// SOLUTION 7
//  Part 2: E0597 "`x` does not live long enough" — fix: print r inside the inner block.
//  Part 3: `longer` fails with E0106 (two sources, compiler can't tell which) —
//          chapter 10 adds lifetime annotations; for now return an owned String.
fn make_greeting() -> String {
    let s = String::from("hello");
    s // ownership moves OUT to the caller; nothing dangles
}

fn pick_first(a: &String) -> &String {
    a
}

fn longer(a: &String, b: &String) -> String {
    if a.len() > b.len() { a.clone() } else { b.clone() }
}

fn main() {
    let g = make_greeting();
    println!("{g}");

    // Part 2 fixed: use r while x is still alive
    let r;
    {
        let x = String::from("inner");
        r = &x;
        println!("{r}");
    }

    let a = String::from("short");
    let b = String::from("longer one");
    println!("{} / {}", pick_first(&a), longer(&a, &b));
}
