<!-- TODO Reviewed 2026-11-20. -->

# Task tracking

[Open GitHub issues][issues] track acceptance criteria, validation results, and blockers.

<!-- recommended-issue-order:start -->

## Open work

| Area | Next action |
| --- | --- |
| [Dependency updates and advisories][deps] | Track the [book ZIP alerts][book-zip] while ggez requires ZIP 8.x. Recheck the [GPU decompression dependency][gpu] and [Watt Git patch][watt] when their upstream constraints change. |
| [License review][licenses] | Decide how to handle the [Creusot example][creusot] and recheck the exact license declarations by January 14, 2027. |
| [Maintainer decisions][decisions] | Decide the [analytics policy][analytics] and [first-edition PDF requirements][edition]. The epic also tracks external listings, NLP and DSL coverage, bookmarks, and draft selection. |
| [Human review][review] | Select a chapter or repository file group from the epic and record the editorial decision there. |
| [Platform and hardware validation][hosts] | Run [Wasmer Singlepass on macOS][wasmer], verify [screen-reader and backend behavior][gui], or exercise the [firmware and physical-device examples][devices]. |
| [Code examples][examples] | Decide whether to retain the embedded [SurrealDB example][surreal] after the [verified WebSocket and license comparison][surreal-comparison]. |
| [PDF accessibility][pdf] | Use the [verified full-book PDF and checksum][pdf-artifact] to check [screen-reader reading order, multi-page tables, and keyboard link access][reading]. |

<!-- recommended-issue-order:end -->

The standalone example lockfile refresh at `160484d7b` passed the hosted audit, PostgreSQL
examples, and Windows, macOS, and Linux checks. [Validation results][lockfile-checks]

After the standalone Toasty SQLite upgrade at `dd757ff61`, `just deny` passed across all
14 configured workspaces. [Audit results][audit-sweep]

[issues]: https://github.com/john-cd/rust_howto/issues?q=is%3Aissue+is%3Aopen
[deps]: https://github.com/john-cd/rust_howto/issues/2116
[lockfile-checks]: https://github.com/john-cd/rust_howto/issues/2116#issuecomment-7612551622
[audit-sweep]: https://github.com/john-cd/rust_howto/issues/2591#issuecomment-7620516833
[gpu]: https://github.com/john-cd/rust_howto/issues/2604
[watt]: https://github.com/john-cd/rust_howto/issues/2461
[licenses]: https://github.com/john-cd/rust_howto/issues/2283
[creusot]: https://github.com/john-cd/rust_howto/issues/2603
[book-zip]: https://github.com/john-cd/rust_howto/issues/2402
[decisions]: https://github.com/john-cd/rust_howto/issues/2215
[analytics]: https://github.com/john-cd/rust_howto/issues/2409
[edition]: https://github.com/john-cd/rust_howto/issues/2417
[review]: https://github.com/john-cd/rust_howto/issues/2216
[hosts]: https://github.com/john-cd/rust_howto/issues/2240
[wasmer]: https://github.com/john-cd/rust_howto/issues/2431
[gui]: https://github.com/john-cd/rust_howto/issues/2428
[devices]: https://github.com/john-cd/rust_howto/issues/2355
[examples]: https://github.com/john-cd/rust_howto/issues/2435
[surreal]: https://github.com/john-cd/rust_howto/issues/2282
[surreal-comparison]: https://github.com/john-cd/rust_howto/issues/2282#issuecomment-7620054294
[pdf]: https://github.com/john-cd/rust_howto/issues/2444
[pdf-artifact]: https://github.com/john-cd/rust_howto/issues/2454#issuecomment-7607428700
[reading]: https://github.com/john-cd/rust_howto/issues/2454
