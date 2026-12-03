// SOLUTION 3 — answers. Compiling cases are uncommented; failing cases
// stay commented with their error code.
fn main() {
    { // CASE 1: YES — i32 is Copy
        let a = 5;
        let b = a;
        println!("{a} {b}");
    }
    { // CASE 2: YES — bool is Copy
        let a = true;
        let b = a;
        println!("{a} {b}");
    }
    { // CASE 3: YES — a tuple is Copy if ALL its fields are Copy
        let a = (1, 2.5);
        let b = a;
        println!("{} {}", a.0, b.0);
    }
    { // CASE 4: YES — an array is Copy if its element type is Copy
        let a = [1, 2, 3];
        let b = a;
        println!("{} {}", a[0], b[0]);
    }
    { // CASE 5: NO (E0382) — String owns heap data: moved
        // let a = String::from("x");
        // let b = a;
        // println!("{a}");
    }
    { // CASE 6: NO (E0382) — Vec owns heap data; Copy elements don't help
        // let a = vec![1, 2, 3];
        // let b = a;
        // println!("{}", a.len());
    }
    { // CASE 7: NO (E0382) — one non-Copy field makes the whole tuple move
        // let a = (1, String::from("hi"));
        // let b = a;
        // println!("{}", a.0);
    }
    { // CASE 8: YES — clone makes an independent copy
        let a = String::from("x");
        let b = a.clone();
        println!("{a} {b}");
    }
    { // CASE 9: YES — a shared reference (&T) is Copy: any number of readers
        let s = String::from("x");
        let r1 = &s;
        let r2 = r1;
        println!("{r1} {r2}");
    }
    { // CASE 10: NO (E0382) — &mut is NOT Copy: there can be only one writer
        // let mut s = String::from("x");
        // let r1 = &mut s;
        // let r2 = r1;
        // println!("{r2}");
        // println!("{r1}");
    }

    println!("Rule: Copy = fixed-size, stack-only, safe to duplicate bit-for-bit");
    println!("(ints, floats, bool, char, &T, tuples/arrays of Copy). Owns heap data = Move.");
    println!("Shared refs copy because many readers is safe; &mut moves because one writer.");
}
