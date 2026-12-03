// SOLUTION 8 — four fixes, four different trade-offs.
// Error: E0596 — name is &Vec (R only); push needs W.

// A: ask for &mut — works, but MUTATES THE CALLER'S DATA
fn stringify_a(name: &mut Vec<String>) -> String {
    name.push(String::from("Esq."));
    name.join(" ")
}

// B: take ownership — caller loses the Vec
fn stringify_b(mut name: Vec<String>) -> String {
    name.push(String::from("Esq."));
    name.join(" ")
}

// C: clone the whole Vec just to push one element — wasteful
fn stringify_c(name: &Vec<String>) -> String {
    let mut copy = name.clone();
    copy.push(String::from("Esq."));
    copy.join(" ")
}

// D: don't mutate the input at all — build the output  (best)
fn stringify_d(name: &Vec<String>) -> String {
    let mut full = name.join(" ");
    full.push_str(" Esq.");
    full
}

fn main() {
    let mut name = vec![String::from("Ferris"), String::from("Jr.")];

    println!("D: {}", stringify_d(&name));
    println!("C: {}", stringify_c(&name));
    println!("name unchanged: {}", name.join(" "));

    println!("A: {}", stringify_a(&mut name));
    println!("name after A (surprise, mutated!): {}", name.join(" "));

    println!("B: {}", stringify_b(name));
    // println!("{}", name.len());   // E0382: name moved into stringify_b
}
