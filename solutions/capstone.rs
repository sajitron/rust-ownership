// SOLUTION — compare with yours only after you have finished!
// ═══════════════════════════════════════════════════════════════
// 🏁 CAPSTONE — THE NOTEBOOK              ⏱ ~45-60 min, in 8 milestones
// ═══════════════════════════════════════════════════════════════
//
// You're building the core of a tiny note-taking tool. Notes are Strings,
// stored in a Vec<String>. Every milestone is a function that forces ONE
// ownership idea. The tests tell you when each one is right.
//
//   Milestone  Idea it locks in
//   ─────────  ────────────────────────────────────────────────────
//   M1         move a value INTO a function (and into a Vec)
//   M2         read-only borrow  (&)
//   M3         return a reference that borrows from the argument
//   M4         mutate in place through &mut
//   M5         move a value OUT of a collection
//   M6         two &mut at once — on two DIFFERENT things
//   M7         slices (&str)
//   M8         ★ stretch: a Vec of slices that borrows from the notes
//
// HOW TO WORK
//   • Replace each `todo!(...)` with real code, one milestone at a time.
//   • Test just that milestone:   cargo test --bin capstone m1
//     (use m2, m3, ... for the others; no argument runs everything)
//   • Stuck on a compiler error? Name the permission you're missing
//     (R / W / O) before you change anything.
//   • When all tests pass, run the story:   cargo run --bin capstone
//     Then do the 🔬 experiments at the bottom of main.
//
// RULES: no looking at solutions/capstone.rs until you've fought with it.
//   You may only use things from chapter 4 and earlier: Vec methods
//   .push() .remove(i) .len() and indexing, String methods .len()
//   .to_uppercase() .as_bytes(), `for` loops, ranges, `&s[a..b]`.

fn add_note(notes: &mut Vec<String>, note: String) {
    notes.push(note); // ownership of `note` moves into the Vec
}

fn total_chars(notes: &Vec<String>) -> usize {
    let mut total = 0;
    for n in notes {
        total += n.len();
    }
    total
}

fn longest_note(notes: &Vec<String>) -> &String {
    let mut best = 0;
    for i in 0..notes.len() {
        if notes[i].len() > notes[best].len() {
            best = i;
        }
    }
    &notes[best]
}

fn shout_all(notes: &mut Vec<String>) {
    for i in 0..notes.len() {
        notes[i] = notes[i].to_uppercase();
    }
}

fn remove_note(notes: &mut Vec<String>, index: usize) -> String {
    notes.remove(index)
}

fn archive_note(notes: &mut Vec<String>, archive: &mut Vec<String>, index: usize) {
    let note = notes.remove(index);
    archive.push(note);
}

fn first_word(text: &str) -> &str {
    let bytes = text.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &text[0..i];
        }
    }
    &text[..]
}

fn headlines(notes: &Vec<String>) -> Vec<&str> {
    let mut out = Vec::new();
    for n in notes {
        out.push(first_word(n));
    }
    out
}

// ═══════════════════════════════════════════════════════════════
// Given to you — already finished, read-only helper:
fn print_notes(label: &str, notes: &Vec<String>) {
    println!("{label} ({} notes)", notes.len());
    for n in notes {
        println!("   - {n}");
    }
}

fn main() {
    let mut notes: Vec<String> = Vec::new();
    let mut archive: Vec<String> = Vec::new();

    // M1
    let milk = String::from("buy milk and eggs");
    add_note(&mut notes, milk);
    add_note(&mut notes, String::from("learn ownership properly"));
    add_note(&mut notes, String::from("call mom"));
    print_notes("after adding", &notes);

    // M2 + M3
    println!("total bytes: {}", total_chars(&notes));
    println!("longest note: {}", longest_note(&notes));

    // M4
    shout_all(&mut notes);
    print_notes("after shouting", &notes);

    // M5
    let removed = remove_note(&mut notes, 0);
    println!("removed: {removed}");

    // M6
    archive_note(&mut notes, &mut archive, 0);
    print_notes("notes", &notes);
    print_notes("archive", &archive);

    // M7 + M8
    println!("first word: {}", first_word("hello brave new world"));
    add_note(&mut notes, String::from("write more rust"));
    let heads = headlines(&notes);
    println!("headlines: {} headline(s), first = {}", heads.len(), heads[0]);

    // ───────────────────────────────────────────────────────────
    // 🔬 EXPERIMENTS — predict the error code, uncomment ONE, run
    // `cargo check --bin capstone`, re-comment. Then explain each in
    // terms of R / W / O.
    // ───────────────────────────────────────────────────────────

    // 1. Use a value after it moved into a function:
    //      let a = String::from("x");
    //      add_note(&mut notes, a);
    //      println!("{a}");
    //
    // 2. Hold a borrowed result, then mutate the notebook:
    //      let longest = longest_note(&notes);
    //      add_note(&mut notes, String::from("another"));
    //      println!("{longest}");
    //
    // 3. Alias the same Vec as two &mut:
    //      archive_note(&mut notes, &mut notes, 0);
    //
    // 4. Hold the headlines, then shout:
    //      let h = headlines(&notes);
    //      shout_all(&mut notes);
    //      println!("{}", h[0]);
    //
    // 5. Write a helper that moves out of a borrow:
    //      fn first_note(notes: &Vec<String>) -> String { notes[0] }
    //    Then fix it two ways: return &String, or return a clone.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(x: &str) -> String {
        x.to_string()
    }

    #[test]
    fn m1_add_note() {
        let mut notes = Vec::new();
        add_note(&mut notes, s("a"));
        add_note(&mut notes, s("b"));
        assert_eq!(notes, vec![s("a"), s("b")]);
    }

    #[test]
    fn m2_total_chars() {
        let notes = vec![s("ab"), s("cde"), s("")];
        assert_eq!(total_chars(&notes), 5);
        assert_eq!(total_chars(&Vec::new()), 0);
        // notes still usable afterwards:
        assert_eq!(notes.len(), 3);
    }

    #[test]
    fn m3_longest_note() {
        let notes = vec![s("hi"), s("hello"), s("hey"), s("world")];
        assert_eq!(longest_note(&notes), "hello"); // first wins ties
        let one = vec![s("solo")];
        assert_eq!(longest_note(&one), "solo");
    }

    #[test]
    fn m3_longest_note_borrows_not_copies() {
        let notes = vec![s("aa"), s("bbbb")];
        let r = longest_note(&notes);
        // same address as the element inside the vec => it's a borrow
        assert!(std::ptr::eq(r, &notes[1]));
    }

    #[test]
    fn m4_shout_all() {
        let mut notes = vec![s("hi"), s("Bob")];
        shout_all(&mut notes);
        assert_eq!(notes, vec![s("HI"), s("BOB")]);
    }

    #[test]
    fn m5_remove_note() {
        let mut notes = vec![s("a"), s("b"), s("c")];
        let got = remove_note(&mut notes, 1);
        assert_eq!(got, "b");
        assert_eq!(notes, vec![s("a"), s("c")]);
    }

    #[test]
    fn m6_archive_note() {
        let mut notes = vec![s("a"), s("b"), s("c")];
        let mut archive = vec![s("old")];
        archive_note(&mut notes, &mut archive, 2);
        archive_note(&mut notes, &mut archive, 0);
        assert_eq!(notes, vec![s("b")]);
        assert_eq!(archive, vec![s("old"), s("c"), s("a")]);
    }

    #[test]
    fn m7_first_word() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("single"), "single");
        assert_eq!(first_word(""), "");
        assert_eq!(first_word("a b c"), "a");
        // works on a &String too (deref coercion)
        let owned = s("owned text");
        assert_eq!(first_word(&owned), "owned");
    }

    #[test]
    fn m8_headlines() {
        let notes = vec![s("buy milk"), s("call mom"), s("rust")];
        assert_eq!(headlines(&notes), vec!["buy", "call", "rust"]);
        assert_eq!(headlines(&Vec::new()), Vec::<&str>::new());
    }
}
