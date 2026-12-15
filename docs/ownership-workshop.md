<!-- TODO Reviewed ??-??-2026 -->

# Ownership and borrowing workshop

**45 minutes · one prepared checkout per learner · no network during the exercise**

Read [Ownership and Borrowing](../bk/src/language/ownership_and_borrowing.md) and
[Slices](../bk/src/language/slices.md) first. You will repair a move, borrow a word,
then reuse the same idea on a list of readings.

## Prepare before the session

Use a fresh checkout with its pinned submodules, Just, Bash (Git Bash on Windows),
the [pinned Rust toolchain](../rust-toolchain.toml) and a native linker installed.
Run the commands from the repository root. Set up each machine before going offline.

```sh
just ownership verify
just ownership prepare
just ownership
```

The first command must report the starter's `E0382` and four passing solution tests.
The second copies the [starter](../workshops/ownership/starter/exercise.rs.in) to
`workshops/ownership/learner/exercise.rs`. It refuses to overwrite an existing
learner directory. The third command checks your copy and should fail with
`use of moved value` until you make your first repair. Save a copy of your work
outside the checkout before cleaning ignored files.

## Exercise

Edit only `workshops/ownership/learner/exercise.rs`. Run `just ownership` after
each change. Keep the public signatures and [shared checks](../workshops/ownership/checks.rs)
unchanged. Use the standard library. Avoid cloning, collecting, leaking memory
and allocating new strings or vectors.

| Minutes | Task | Evidence |
| --- | --- | --- |
| 0–5 | Run the starter. Identify which call takes ownership of the message. | Explain why the later use fails. |
| 5–15 | Repair `inspect`. Return the original string and its byte count. | `café` takes five UTF-8 bytes. The caller can append a character. |
| 15–25 | Implement `first_token`. Skip leading whitespace and stop at the next whitespace character. | `blue sky` gives `Some("blue")`. Empty or whitespace-only input gives `None`. |
| 25–38 | Without hints, implement `valid_prefix` for sensor readings. Stop at the first invalid record. | For valid, invalid, valid, return just the first record. Also handle empty, all-valid and invalid-first input. |
| 38–45 | Explain each return value to a partner. | Identify the owner, when the borrow ends and why a later mutation is safe. |

## Optional hints

Read one hint at a time. Try the transfer task independently before reading the last hint.

1. Does a function need to own a string to measure its length? Change the private helper and its call together.
2. A string's whitespace iterator yields borrowed words. Its first item is already optional.
3. Find the position of the first invalid record. If there is none, the end of the slice is the right boundary. Borrow the range before that boundary.

## Facilitator notes

Keep the [worked solution](../workshops/ownership/solution/exercise.rs) separate
until the debrief. Run `just ownership solution` to check it without changing
the learner's file. The helper borrows only during the call, so the owner can
move into the returned tuple. The word and the prefix both borrow storage from
the caller. After the last use of a shared borrow, the caller can mutate its data.

Award one point for each item. Record reasoning separately from the automated result.

- The original owner is returned intact with its byte count.
- The first token borrows from the input and handles Unicode whitespace and empty input.
- The prefix borrows the correct contiguous records, including the boundary cases.
- The learner explains the ownership and lifetime of both returned slices.

Inspect the implementation for unnecessary allocations. The tests check addresses
and reuse of the owner, but cannot detect every temporary allocation.

For the [five-learner pilot](https://github.com/john-cd/rust_howto/issues/2605),
print this table. Record anonymous results, keep timing and hints separate from the
score, and ask the team lead whether they would book a second session.

| Learner | Transfer completed independently? | Minutes | Hints used | Tests / 3 points | Explanation / 1 point |
| --- | --- | --- | --- | --- | --- |
| A | | | | | |
| B | | | | | |
| C | | | | | |
| D | | | | | |
| E | | | | | |
