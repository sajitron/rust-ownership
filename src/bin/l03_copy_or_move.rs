// ═══════════════════════════════════════════════════════════════
// LESSON 3 — COPY OR MOVE? (the prediction game)   ⏱ ~10 min
// ═══════════════════════════════════════════════════════════════
//                                              📖 Book 4.1
// IDEA
//   Small fixed-size values that live entirely on the stack are COPIED
//   on assignment (integers, bool, char, ...). Anything that owns heap
//   data is MOVED. Why do some types copy and others move? That is the
//   whole question here.
//
// STATUS: ✅ compiles as-is (every case starts commented out).
//   Run:  cargo run --bin l03_copy_or_move
//
// HOW TO PLAY — for EACH case, in order:
//   1. Read the commented code. Write PREDICT: compiles? yes / no
//      (and if no, which line is the problem).
//   2. Select the lines, toggle comments (Ctrl+/ or Cmd+/ in VS Code).
//   3. Run `cargo check --bin l03_copy_or_move` (fast, doesn't run).
//   4. Re-comment it if it fails, so the next case can be tested alone.
//
// Keep score: ____ / 10 predicted correctly.
//
// ✅ DONE WHEN: you can finish this sentence for every case:
//   "This compiles/fails because the type is ____ and Copy means ____."

fn main() {
    {
        // CASE 1      Compiles because integers are copied on assigment, not moved
        // let a = 5;
        // let b = a;
        // println!("{a} {b}");
    }

    {
        // CASE 2      Compiles because booleans are copied on assignment, not moved
        // let a = true;
        // let b = a;
        // println!("{a} {b}");
    }

    {
        // CASE 3       Compiles because Tuples of copyable types are also copied
        // let a = (1, 2.5);
        // let b = a;
        // println!("{} {}", a.0, b.0);
    }

    {
        // CASE 4      Compiles because arrays of copyable types are also copied
        // let a = [1, 2, 3];
        // let b = a;
        // println!("{} {}", a[0], b[0]);
    }

    {
        // CASE 5      Does not compile because type "String" owns heap data
        // let a = String::from("x");
        // let b = a;
        // println!("{a}");
    }

    {
        // CASE 6      Does not compile because vector owns heap data
        // let a = vec![1, 2, 3];
        // let b = a;
        // println!("{}", a.len());
    }

    {
        // CASE 7      Does not compile because Tuple contains both copyable (int) and movable (String) types
        // let a = (1, String::from("hi"));
        // let b = a;
        // println!("{}", a.0);
    }

    {
        // CASE 8      Compiles because b is a clone of a, so a is never moved
        //     let a = String::from("x");
        //     let b = a.clone();
        //     println!("{a} {b}");
    }

    {
        // CASE 9      Compiles because a shared reference (r1) is copyable
        // let s = String::from("x");
        // let r1 = &s;
        // let r2 = r1;
        // println!("{r1} {r2}");
    }

    {
        // CASE 10     Does not compile because a mutable reference moves on assignment, not copied
        //     let mut s = String::from("x");
        //     let r1 = &mut s;
        //     let r2 = r1;
        //     println!("{r2}");
        //     println!("{r1}");
    }

    println!("Rule of thumb I discovered:");
    // Write it here:
}
