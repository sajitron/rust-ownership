// SOLUTION 6 — permission table
//
//  a  : R O        (no `mut` => no W)          PROBE 1a -> E0596
//  b  : R W O
//
//  POINT 1: v has R W O
//  POINT 2: v has R only (lost W and O)   first has R O   *first has R
//     PROBE 2a v.push(4)      -> E0502 (needs W)
//     PROBE 2b let stolen = v -> E0505 (needs O)
//     PROBE 2c println v[1]   -> compiles (needs only R)
//  POINT 3: v has R W O again — `first` is no longer USED, so the borrow ended
//           even though `first` is still in scope. Borrows end at last use.
//  POINT 4: v has NOTHING   m has R O   *m has R W
//     PROBE 4a v.len()        -> E0502 (v lost R while &mut is alive)
//  POINT 5: v has R W O again (m's last use was push)
//
//  PROBE 3a: `r += 1` -> E0368 / type error: r is a POINTER (&mut i32), not a
//            number. You write through it with *r.  Method calls like
//            r.push_str() auto-dereference, which is why you rarely see the star there.
fn main() {
    let a = String::from("a");
    let mut b = String::from("b");
    b.push_str("x");

    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("{}", v[1]);
    println!("first = {first}");
    v.push(4);
    let m = &mut v;
    m.push(5);
    println!("v has {} items", v.len());

    let mut x = 10;
    let r = &mut x;
    *r += 1;
    println!("x = {x}");
    let _ = a;
}
