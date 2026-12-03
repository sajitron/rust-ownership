// SOLUTION 4
//  🧪 B fails with E0596: "cannot borrow `*s` as mutable, as it is behind a `&` reference"
//     (&String gives *s only R — no W.)
//  🧪 C fails with E0505: "cannot move out of `text` because it is borrowed"
//     (while r is alive, text has lost O.)
fn print_len(s: &String) {
    println!("'{s}' is {} bytes long", s.len());
}

fn is_long(s: &String) -> bool {
    s.len() > 10
}

fn main() {
    let text = String::from("borrow me");

    print_len(&text);
    print_len(&text);
    println!("still mine: {text}");

    // 🧪 A
    let r1 = &text;
    let r2 = &text;
    let r3 = &text;
    println!("{r1} {r2} {r3}");

    // 🛠 D
    println!("long? {}", is_long(&text));
    println!("long? {}", is_long(&text));
    println!("text is still mine: {text}");
}
