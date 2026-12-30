<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Dependencies

DTT keeps third-party dependencies to the minimum, and the set may only
shrink. `scripts/dependency-gate.py` fails in CI when a crate, GitHub
Action, container image or CI tool appears that is not in
`scripts/dependency-baseline.json`. Removing one always passes; run the
script with `--update` to record the smaller set. A new one needs the
maintainer's approval by name, recorded here.

## Compiled into your program

| Crate | When | Why |
| :--- | :--- | :--- |
| `time` | always | Calendar arithmetic, formatting and parsing primitives |
| `thiserror` | always | Derives `std::error::Error` for the error types |
| `pastey` | always | Builds the identifiers in the `dtt_is_valid_function!` macro |
| `serde`, `serde_json` | `serde` feature (on by default) | Serialisation as RFC 3339 strings |
| `tzdb_data`, `tz-rs` | `iana-tz` feature (off by default) | The IANA timezone database as static data |

## Used only to build or test

| Crate | Why |
| :--- | :--- |
| `version_check` | Clear error on a Rust older than the supported minimum |
| `criterion` | Benchmarks, and the 200 ns parsing budget |
| `proptest` | Property tests for round trips |
| `regex` | Checks formatted output in tests |
| `serial_test` | Runs the tests that set an environment variable one at a time |
| `stats_alloc` | Proves `format_rfc3339_into` does not allocate |

## Decisions

| Date | Change | Decision |
| :--- | :--- | :--- |
| 2026-12-29 | `markdownlint-cli2` 0.18.1 (CI) | Approved by the maintainer: Markdown checks |
| 2026-12-29 | `ossf/scorecard-action`, `github/codeql-action` (CI) | Approved by the maintainer: the OpenSSF Scorecard and its upload |
| 2026-12-29 | `rust-code-analysis-cli` 0.0.25 (CI) | Approved by the maintainer: the complexity ceilings |
| 2026-12-29 | `assert_cmd` (tests) | Removed with the `dtt` program it tested |
