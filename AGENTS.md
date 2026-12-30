<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# AGENTS.md: dtt

Rules for anyone, human or agent, changing this repository. The
portfolio-wide standard (`~/Code/AGENTS.md`) applies too; where this file
is more specific, it wins.

## What DTT is

DTT is a Rust library for dates, times and timezones, built on the `time`
crate. Its core value is that it fails rather than guesses: ambiguous
timezone codes, mixed-sign offsets and times without an offset are
errors, and what it formats it parses back to the same instant. A change
that makes it guess is a regression, whatever else it improves.

## Rules

1. **Branch.** Work for the next release goes on `feat/v<next-version>`,
   one `0.0.1` above the current version, and reaches `main` through that
   branch's single pull request.
2. **Commits** are signed and signed off, `<type>: <subject>` in at most
   50 characters, with an `Assisted-by:` trailer when an agent helped.
3. **The README is compiled.** `src/lib.rs` includes it, so every Rust
   block in it is a doctest.
4. **No `unsafe`**, and no new lint suppressions.
5. **Complexity ceilings** (cyclomatic 10, cognitive 15, Halstead
   difficulty 30, 60 lines per function, 500 per file) hold for code you
   write or touch. `scripts/complexity-baseline.json` lists the existing
   offenders and only shrinks.
6. **No new dependency** of any kind without the maintainer's approval of
   it by name, recorded in [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md).
7. **Minimum Rust** moves only as [docs/msrv-policy.md](docs/msrv-policy.md)
   allows.

## The one command

```bash
make verify
```

It runs the format check, clippy, the tests and the gates in `scripts/`.
CI also measures coverage (99% of lines, 100% of functions) and the
200 ns parsing budget (`make bench-check`).

## Leave alone

- `LICENSE-*` and signing configuration, unless the task is about them.
- Published tags and releases.
