# Ownership Lab 🦀

Hands-on companion for **Rust Book chapter 4** (ownership, references & borrowing,
fixing ownership errors, slices). Eleven tiny programs plus a capstone. Nothing here
needs knowledge beyond chapter 4.

## How it works

Each lesson is one file in `src/bin/`. The loop is always the same:

1. **PREDICT** — write down what you think the compiler will say.
2. **RUN** — `cargo run --bin l01_moves` (or `cargo check --bin ...` for speed).
3. **READ** the error. The compiler is the tutor; every lesson names the error code to look for.
4. **FIX** it — usually in more than one way, so you learn the trade-offs.
5. **EXPLAIN** it in a comment, in one sentence.

Each file header tells you: the idea, whether it starts ❌ (broken) or ✅ (compiles),
a time box, and a "done when" check.
Answers live in `solutions/` — peek only after you've fought with it.

Tip: install the **rust-analyzer** VS Code extension. The red squiggles show the same
errors as you type, and hovering shows the borrow checker's explanation.

## Plan (four sittings, ≤ 45 min each)

| Sitting | Lessons | Focus |
|---|---|---|
| 1 | L1 moves · L2 functions · L3 copy-or-move | Who owns what? |
| 2 | L4 shared `&` · L5 `&mut` · L6 R/W/O trace | Borrowing + permissions |
| 3 | L7 dangling · L8 permissions · L9 aliasing · L10 move-out | Fixing real errors |
| 4 | L11 slices · **capstone** | Put it together |

Mark progress as you go:

- [x] L1 `l01_moves`
- [x] L2 `l02_functions`
- [x] L3 `l03_copy_or_move`
- [ ] L4 `l04_shared_refs`
- [ ] L5 `l05_mut_refs`
- [ ] L6 `l06_permissions`
- [ ] L7 `l07_dangling`
- [ ] L8 `l08_not_enough_permissions`
- [ ] L9 `l09_aliasing`
- [ ] L10 `l10_move_out`
- [ ] L11 `l11_slices`
- [ ] 🏁 Capstone: M1 · M2 · M3 · M4 · M5 · M6 · M7 · M8★

## Capstone

`src/bin/capstone.rs` is a tiny notebook app. You fill in eight `todo!()` functions,
one per ownership idea. Tests tell you when each is right:

```
cargo test --bin capstone m1      # just milestone 1
cargo test --bin capstone         # everything
cargo run  --bin capstone         # the full story, once tests pass
```

Then do the five 🔬 experiments at the bottom of `main`: break your own working program
on purpose and explain each error in terms of R / W / O.

## Stuck? The 3-question rule

Before changing any code, answer out loud:

1. **Who owns this value right now?**
2. **Which permission am I missing** — R, W or O — and why?
3. **Which borrow is still alive**, and when is its *last use*?

See `CHEATSHEET.md` for the one-page mental model and an error-code decoder.
