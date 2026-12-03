# Ownership cheat sheet (chapter 4 on one page)

## The three rules
1. Every value has exactly **one owner**.
2. When the owner goes out of scope, the value is **dropped** (freed).
3. Assigning or passing a non-`Copy` value **moves** it; the old name is dead.

`Copy` types (ints, floats, `bool`, `char`, `&T`, tuples/arrays of Copy) are duplicated instead.
Anything owning heap data (`String`, `Vec`) moves.

## Borrowing = locks, checked at compile time
| You write | Meaning | Lock analogy | How many at once |
|---|---|---|---|
| `&x` | read-only borrow | read lock | any number |
| `&mut x` | exclusive borrow | write lock | exactly one, and no readers |

**Many readers XOR one writer.** A borrow lives from creation to its **last use**, not to the end of the scope.

## Permissions (the interactive book's model)
`R` read · `W` write · `O` own (move/drop)

| Situation | Owner `x` has | Reference / `*ref` has |
|---|---|---|
| `let x` | R O | — |
| `let mut x` | R W O | — |
| while `&x` is alive | **R** only | `r`: R O · `*r`: R |
| while `&mut x` is alive | **nothing** | `r`: R O · `*r`: R W |
| after the ref's last use | permissions return | — |

## Error decoder
| Code | Plain English | Usual fixes |
|---|---|---|
| E0382 | used a value after it moved | clone · borrow instead · return it back · restructure |
| E0505 | moved a value while it was borrowed | finish using the borrow first |
| E0499 | two `&mut` at once | end the first one's use · restructure |
| E0502 | `&` and `&mut` overlap (or `&mut` + owner read) | reorder · clone out · index loop |
| E0596 | mutating through `&`, or a non-`mut` binding | `&mut` / `let mut` · or don't mutate the input |
| E0507 | moving out of a borrow | borrow · `.clone()` · `.remove(i)` |
| E0106 | returned reference has no source to borrow from | return an owned value (lifetimes: ch. 10) |
| E0597 | reference outlives its owner | use it earlier · widen the owner's scope |
| E0308 | mismatched types (often `&T` vs `&mut T`) | match the signature |

## "Which fix?" order of preference
1. **Borrow** (`&` / `&mut`) — free and clear.
2. **Restructure** so the borrow ends before the conflicting use.
3. **Return an owned value** instead of a reference.
4. **`.clone()`** — correct but pays an allocation; fine when it's simple.
5. Take **ownership** only when the function genuinely consumes the value.

## Parameter types, cheat version
- Just looking: `&str`, `&[T]`, `&String`, `&Vec<T>` (prefer `&str` / `&[T]`)
- Changing it for the caller: `&mut String`, `&mut Vec<T>`
- Consuming it: `String`, `Vec<T>`

# Copy vs Move in Rust

## Copied on assignment (`Copy` types)

| Type | Example | Why it copies |
|---|---|---|
| Integers | `i32`, `u8`, `usize` | Fixed size and entirely on the stack. A bit-for-bit duplicate is cheap and safe. |
| Floats | `f64`, `f32` | Same as integers. |
| `bool` | `true` | Same as integers. |
| `char` | `'x'` | Same as integers. |
| Shared references | `&String`, `&str`, `&[i32]` | Copying a pointer is harmless. Many readers at once is allowed. |
| Tuples of `Copy` types | `(i32, f64)` | A tuple is `Copy` only if every field is `Copy`. |
| Arrays of `Copy` types | `[i32; 3]` | Same all-or-nothing rule, with the element type deciding. |

## Moved on assignment (non-`Copy` types)

| Type | Example | Why it moves |
|---|---|---|
| `String` | `String::from("hi")` | Owns heap memory. Two owners would free it twice, so ownership transfers instead. |
| `Vec<T>` | `vec![1, 2, 3]` | Owns a heap buffer. It moves even when the elements are `Copy`. |
| Mutable references | `&mut String` | Only one writer may exist at a time, so duplicating one would break that guarantee. |
| Tuples or arrays containing any non-`Copy` item | `(1, String::from("x"))` | One non-`Copy` field makes the whole value move. |
| Your own structs (chapter 5) | `struct User {..}` | They move by default. You must explicitly opt in to `Copy`. |

## Rule of thumb

If a value owns heap data, it moves. If it is small, fixed-size and lives only on the stack, it copies.

To keep using a moved value, call `.clone()` for a deep copy, or borrow it with `&`.

Lesson 3 in the lab (`l03_copy_or_move`) has ten cases you can run to check each row.
