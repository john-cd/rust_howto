<!-- TODO Reviewed ??-??-2026 -->

# Ownership and borrowing workshop

Proposal [#2605](https://github.com/john-cd/rust_howto/issues/2605)

Use [Ownership and Borrowing](../bk/src/language/ownership_and_borrowing.md) and
[Slices](../bk/src/language/slices.md) as prerequisites.

## Requirements

A team lead should be able to run a 45-minute offline exercise using the published ownership and
slices chapters. Supply a prepared starter, optional hints, a separate worked solution and a
short scoring guide. Keep the existing chapters freely usable without registration.

Learners repair a moved-value error, return a borrowed token without allocation and handle empty
input. They then transfer the technique to a slice of records. A facilitator checks that each
learner can explain why the result remains valid and use the original owner again.

**Acceptance example.** Given a string containing `blue sky`, the solution returns a slice for
`blue` and leaves the string usable. Empty or whitespace-only input returns no token. The
prepared starter fails for the expected ownership reason, while the solution passes the shared
checks offline.

**Proposed pilot.** Run one session with five learners. Record independent transfer-task
completion, time and hints used. Ask the team lead whether they would book a second facilitated
session before extending the curriculum.

## Proposed design

Keep the book chapter as the concept reference. Put the starter and solution in separate
exercise directories with one shared test suite. Ship the broken starter as a fixture copied to
a temporary learner workspace. Use only the standard library and the documented toolchain.

Use a string token selector for the guided task and a slice of records for transfer. Check empty
and nonempty input, the borrowed return signature and reuse of the original owner. Grade the
learner's explanation of who owns the result separately from test completion.

A scoped Just recipe prepares the workspace and runs the same checks for the solution and
learner submission. Provide printable facilitation notes. Keep accounts, telemetry and payment
infrastructure outside the pilot.
