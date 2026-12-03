// SOLUTION 5
//  Part 1 error chain:  E0596 (&String has no W)  ->  E0308 (mismatched types: &String vs &mut String)
//                       ->  E0596 (`name` is not declared mut)
//  X1 E0499 (second mutable borrow)    X2 E0502 (mutable while immutable borrowed)
//  X3 compiles — r1's last use is before r2 is created, so r1 is already dead
//  X4 E0502 (owner can't even READ while &mut is alive)
fn add_exclaim(s: &mut String) {
    s.push_str("!");
}

fn main() {
    let mut name = String::from("Ferris");
    add_exclaim(&mut name);
    println!("{name}");

    // X3 (the only experiment that compiles)
    let r1 = &mut name;
    r1.push_str("a");
    let r2 = &mut name;
    r2.push_str("b");
    println!("{name}");
}
