# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Breaking

- The `dtt` program is removed: it took no options and only printed a
  welcome message and the version. `cargo install dtt` no longer works.
  The library, `dtt::run()` included, is unchanged.

### Added

- Quality gates in CI and `make verify`: complexity ceilings, a dependency
  baseline that only shrinks, the README's shape and Markdown lint.
- An OpenSSF Scorecard workflow.
- `docs/ARCHITECTURE.md`, `docs/DEPENDENCIES.md`, `AGENTS.md`, a bug report
  form, a pull request template and `.compliance.yml` (tier L2).
- `.github/workflows/release.yml` publishes to crates.io when an
  annotated `vX.Y.Z` tag matching `Cargo.toml` is pushed. It
  authenticates with crates.io Trusted Publishing (OIDC), so no
  long-lived registry token is stored or used, and it skips a version
  already on crates.io so a re-run is harmless.

### Changed

- The README follows the portfolio template. `SECURITY.md` and
  `CODE_OF_CONDUCT.md` move from `.github/` to the root, and the security
  policy now says where to report: a private GitHub advisory.
- The API documentation is served from
  Cloudflare Workers instead of GitHub Pages (`docs-site/wrangler.jsonc`).
  `tools/workers-site.sh` adds 301 redirects from `/`, `/dtt` and
  directory URLs, security headers with a Content-Security-Policy that
  allows rustdoc's inline scripts by hash, and a noindex 404 page served
  with status 404.
- The API documentation moves to <https://docs.dttlib.com>, the `docs.`
  host every project's documentation now uses; canonical URLs, the
  sitemap and the Worker route follow. doc.dttlib.com answers with a 301
  to the same path on docs.dttlib.com.
- CI calls the shared `sebastienrousseau/pipelines` workflows pinned to
  the v0.0.6 commit SHA instead of `@main`, so a push to pipelines no
  longer changes this repository's CI without review; Dependabot moves
  the pin.

### Removed

- The `assert_cmd` test dependency, with the program it tested.

### Security

- `Cargo.lock`: `pin-project-lite` 0.2.17 to 0.2.19 (dev dependency, via
  `serial_test`); 0.2.15 to 0.2.18 were yanked, which failed cargo-audit.

## [0.0.15] - 2026-12-01

### Breaking

- `DateTimeError` gains a variant, `InvalidRange`, returned by
  `DateTimeRange::new` when `start > end`. The enum is not
  `#[non_exhaustive]`, so downstream code that matches every
  `DateTimeError` variant without a wildcard arm (`_ =>`) stops
  compiling until it handles `InvalidRange` or adds a wildcard arm.
  Code that only constructs, propagates or displays the error is
  unaffected.

### Added

- IANA timezones with DST behind the new opt-in `iana-tz` feature
  (#115): `DateTime::new_with_tz_iana("Europe/London")` and
  `DateTime::convert_to_iana(name)`. Zone data is the IANA database
  (2026f) embedded by `tzdb_data` 0.2.6 as static `tz-rs` 0.7.3
  values; nothing is read from the filesystem. Conversions start from
  an instant, so they are never ambiguous; the policy (post-transition
  offset at the transition instant) is in `docs/iana-dst-policy.md`.
  Unknown names return `DateTimeError::InvalidTimezone`. With the
  feature off (the default) neither crate is in the dependency graph.
  Example: `cargo run --example iana_timezone --features iana-tz`.
- Business-day arithmetic (#134): `is_business_day`,
  `next_business_day`, `previous_business_day` and
  `add_business_days(n)` skip weekends; each has an `_in(&calendar)`
  variant taking a `dtt::business::HolidayCalendar` (one method,
  `is_holiday`). `NoHolidays` is the zero-sized empty calendar. Dates
  are judged in the value's own offset, the time of day is kept, and
  walking past the supported date range returns
  `DateTimeError::InvalidDate` instead of panicking.
- `dtt::range::DateTimeRange` (also in the prelude), a closed range of
  instants with `contains`, `intersects`, `intersection`, `union` and
  `duration` (#132). Bounds are inclusive, like
  `DateTime::is_within_range`, so ranges that touch at one instant
  intersect. New error variant `DateTimeError::InvalidRange` for
  `start > end`.
- `DateTime::parse_rfc2822` for email and HTTP `Date:` headers
  (#133), delegating to `time`'s `Rfc2822` parser: optional weekday,
  two-digit obsolete years, and the RFC's fixed zone names (`UT`,
  `GMT`, `EST`, `EDT`, `CST`, `CDT`, `MST`, `MDT`, `PST`, `PDT`). The
  rustdoc explains why bare `EST` is accepted here but rejected by
  `convert_to_tz`. Failures are `DateTimeError::InvalidFormat`.
- `DateTime::format_iso_week_date` (`2021-W52-6`) and
  `DateTime::format_iso_ordinal_date` (`2022-001`) (#135). Both use
  the value's local date and parse back with `DateTime::parse`.
  `DateTime::parse` already accepted week and ordinal dates through
  `time`'s ISO 8601 parser; this release documents the forms and
  their precedence and pins them with tests (invalid weeks such as
  `2024-W54-1` and days such as `2024-400` are rejected).
- `DateTime::format_rfc3339_into(&mut impl fmt::Write)` appends the
  RFC 3339 form to a caller-owned buffer without allocating (#137).
  The output is byte-identical to `format_rfc3339`, which is
  unchanged. `tests/test_format_into_alloc.rs` counts allocations
  with a global allocator and asserts zero over 1000 calls; criterion
  bench `format_rfc3339_into` added. On an Apple A18 Pro it measures
  12.6 ns against 15.4 ns for `format_rfc3339` (1.2x, short of the
  2x the issue targets: most of the remaining time is the UTF-8 check
  and the copy into the caller's buffer).

### Changed

- `make bench-check` (`tools/bench_regression.sh`) and a new
  `Perf budget` CI job fail when the criterion mean of
  `parse (RFC 3339)` exceeds 200 ns (#136). The parser itself is
  unchanged: a hand-written byte-level fast path was built and
  measured at about 4% faster than `time`'s parser on an Apple A18
  Pro, within noise, so it was not kept.
- Short timezone codes (`EST_USA`, `IST_INDIA`, ...) now resolve
  through a `const` table instead of a `LazyLock<HashMap>`: no
  hashing and no initialisation on first use (#138).
  `new_with_tz` also shifts the Unix timestamp once instead of
  building a UTC date and re-offsetting it. Every code resolves to the
  same offset as before (`tests/test_tz_table.rs`). Criterion on an
  Apple A18 Pro, Rust 1.100.0, median of three interleaved runs
  against 0.0.14: `new_with_tz (EST_USA)` 54.4 ns -> 22.9 ns (-58%),
  `convert_to_tz (EST_USA)` 22.3 ns -> 11.2 ns (-50%).

### Fixed

- `test_sub_duration` and `test_add_negative_days` assumed the day
  before the 1st is always the 31st, so they failed on the 1st of any
  month after a 30-day month. They now derive the expected day from
  `time::Date::previous_day`.
- `dtt_is_valid_function!` failed to compile in any crate that did not
  itself depend on `pastey` (`cannot find pastey in the list of
  imported crates`): the macro named `::pastey`, which resolves in the
  caller's crate. It now reaches `pastey` through a hidden `$crate`
  re-export. This also clears cargo's `unused dependency` warning for
  `pastey`.

### Dependencies

- `rustix` 1.1.4 -> 1.1.6 (dev-only, through `tempfile`) for
  `RUSTSEC-2026-0486`.
- `taiki-e/install-action` 2.88.1 -> 2.90.6 in CI (Dependabot #158,
  #160).
- `regex` 1.13.1 -> 1.13.2 (Dependabot #161).
- `taiki-e/install-action` 2.90.6 -> 2.90.11 in CI (Dependabot #163).
- New optional dependencies `tzdb_data` 0.2.6 and `tz-rs` 0.7.3, only
  with the `iana-tz` feature; new dev-dependency `stats_alloc` 0.1.10
  for the zero-allocation test.

### CI

- Coverage uses the shared workflow's `coverage-engine: llvm` (rustc
  source-based coverage) instead of ptrace, which could count extra
  lines after dependency-only changes.

## [0.0.14] - 2026-11-01

### Changed

- **The MSRV is now Rust 1.89.0** (was 1.88.0), the floor shared by the
  maintainer's Rust crates; the dependency graph alone still needs
  1.88.0. `rust-version`, the `build.rs` check, the MSRV leg of the
  cross-platform matrix, the README, CONTRIBUTING.md and
  `docs/msrv-policy.md` move together.

### Fixed

- **doc.dttlib.com indexing.** `tools/docs-site.sh` (`make docs-site`)
  builds the API docs with `--no-deps` and adds a `robots.txt` that
  keeps crawlers out of `/src/` and `?search=` URLs, a `sitemap.xml` of
  the current item pages, and a canonical link on every page. A
  re-exported item (`dtt::DateTime`, `dtt::AppError`) rendered twice
  now names one canonical URL. A 2024 build that documented every
  dependency left Google requesting pages such as
  `/src/syn/op.rs.html`, which now return 404.
- `.github/workflows/pages.yml` builds and checks the site on every
  pull request and deploys it from `main`. It replaces the shared docs
  job in `ci.yml`, and no longer uploads the stale `gh-pages` branch.

## [0.0.13] - 2026-10-11

### Changed

- Bumped `thiserror` from 2.0.20 to 2.0.21 in the minor-and-patch group.

## [0.0.12] - 2026-08-11

### Changed

- Bumped `time` 0.3.54 -> 0.3.55 in the minor-and-patch group.

## [0.0.11] — 2026-07-24

## [0.0.10] — 2026-06-04

`0.0.10` is a correctness + reliability + supply-chain release. It
also raises the MSRV from `1.80.0` to `1.88.0` under the
security-driven patch-release exception documented in
[`docs/msrv-policy.md`](docs/msrv-policy.md) — the `time` security
upgrade pins `time-core = =0.1.8`, which declares
`rust-version = "1.88.0"`. No earlier `time` release contains the
RUSTSEC fix; downgrading would reintroduce the vulnerability.

### Security

- **Bump `time` to 0.3.47** to pull in the upstream fix for
  [RUSTSEC: time vulnerable to stack exhaustion DoS][rustsec-time]
  (medium severity, affects `>= 0.3.6, < 0.3.47`).
- **Migrate `paste 1.0.15` → `pastey 0.2.1`** to close
  RUSTSEC-2024-0436 (unmaintained). Drop-in fork; the
  `dtt_is_valid_function!` macro now references `::pastey::paste!` via
  absolute path so callers no longer need a `use paste::paste;` import.
- `.cargo/audit.toml` — empty ignore list; `unmaintained`,
  `unsound`, and `notice` advisories are hard errors.
- `cargo-audit` gated in CI on every PR.
- CycloneDX SBOM (`dtt-sbom.cdx.json`) generated and uploaded on every PR.
- `docs/compliance/software-validation-procedure.md` — ISO 13485
  § 4.1.6 SVP committed.
- Branch protection `required_signatures` enforced on `main`.

### Added

- `DateTime::iso_year()` companion to `iso_week()`. Returns the ISO 8601
  week-numbering year, which can differ from the calendar year near year
  boundaries (e.g. `2022-01-01` has ISO year `2021`).
- Disambiguated timezone abbreviations: `EST_USA`, `EST_AUS`, `CST_USA`,
  `CST_CHINA`, `IST_INDIA`, `IST_IRELAND`, `IST_ISRAEL`, plus `ACWST`
  (replacing the incorrect `WADT` label for `+08:45`).
- Regression test for `is_valid_iso_8601` ⇔ `parse` symmetry.
- Regression test for mixed-sign rejection in `new_with_custom_offset`.
- Property tests via `proptest 1.5`: `rfc3339_round_trip`,
  `validator_matches_parser`, `add_days_is_reversible`,
  `equal_instants_hash_equally`, `add_months_12_equals_add_years_1`.
  Regression seed for the historical `year = -1` case committed.
- **Optional `serde` feature** (on by default). Disabling it via
  `default-features = false` drops `serde`, `serde_json`, and
  `time/serde` from the dependency graph (~6 fewer transitive crates).
- `[lints.clippy]` and `[lints.rust]` in `Cargo.toml` as the canonical
  source of truth for universal clippy/rust allowances. Library-only
  strict lints (`pedantic`, `nursery`, `cargo`, `unwrap_used`,
  `expect_used`, `panic`, `result_unit_err`, `clone_on_ref_ptr`) remain
  as inner `#![deny(...)]` attributes in `src/lib.rs` so they apply to
  the lib crate only — integration tests, benches, and examples keep
  their freedom to use `unwrap`/`expect`.
- [`docs/msrv-policy.md`](docs/msrv-policy.md) committed (was
  previously untracked); now also documents the security-driven
  patch-release MSRV-bump exception.
- Coverage gate (`cargo llvm-cov --fail-under-lines 99
  --fail-under-functions 100`) and cross-platform matrix
  (`ubuntu × macos × windows × stable + MSRV`) on `feat/**`.
- Functional example gallery: `parse.rs`, `arithmetic.rs`,
  `timezone.rs`, `validate.rs`.
- `CHANGELOG.md` (this file).

### Changed — Correctness

- **`Eq` / `Ord` / `Hash` are now UTC-normalised.** Two `DateTime` values
  representing the same instant compare equal regardless of which offset
  they were stored in. Previously the derived impls compared offset and
  primitive datetime independently, violating the
  `a == b ⇒ a.cmp(&b) == Equal` contract.
- **`DateTime::parse` is now strict for time-bearing inputs.** Strings
  containing `T` or a space must include an offset; the parser no longer
  silently truncates `2024-01-01T12:00:00` to a date-only midnight.
- **`format_rfc3339` round-trip is guaranteed.** `parse(format(x)) == x`
  for any well-formed `DateTime`.
- **`add_months` no longer overflows or returns wrong results for negative
  totals.** Year/month arithmetic uses `checked_*` and `div_euclid` /
  `rem_euclid`.
- **`is_valid_iso_8601` mirrors `parse` exactly.** The validator no longer
  accepts strings the parser would reject.
- **`is_valid_year` is bounded to `-9999..=9999`** (the actual `time::Date`
  range), so the validator and `from_components` always agree.
- **`new_with_custom_offset` rejects mixed-sign inputs.** Calls like
  `(5, -30)` now return `InvalidTimezone` instead of silently producing
  `+05:30`.
- **`DateTime::default()` returns the Unix epoch** (`1970-01-01T00:00:00Z`)
  instead of the current wall-clock time, making it deterministic.
- **`dtt_diff!` returns `Option<i64>`** instead of `panic!`-ing on parse
  failure. `dtt_diff_seconds!` and `dtt_diff_days!` propagate this.
- **`format_iso8601` removed** — it was a byte-identical duplicate of
  `format_rfc3339` after the round-trip fix. Use `format_rfc3339`.
- **`dtt_create_vec!` removed** — it was a redundant alias for `vec![]`.

### Changed — Encapsulation & Architecture

- `DateTime::{datetime, offset}` are now `pub(crate)`. Use the public
  accessors (`year()`, `month()`, ..., `offset()`) and constructors.
- Custom `serde` impls round-trip `DateTime` via canonical RFC 3339
  strings instead of field-based serialization (cfg-gated behind the
  `serde` feature).
- **Modularised `src/datetime.rs`** (2,492 lines) into
  `src/datetime/{mod,builder,validate,tests}.rs` —
  `mod.rs` (1,645) + `builder.rs` (159) + `validate.rs` (95) +
  `tests.rs` (623). Public API is unchanged; existing
  `dtt::datetime::{DateTime, DateTimeBuilder}` paths still resolve.

### Changed — Build & Tooling

- **MSRV `1.80.0` → `1.88.0`.** Required by `time-core = =0.1.8`
  (transitive of `time 0.3.47`), which declares
  `rust-version = "1.88.0"` and uses Cargo's `edition2024` feature.
  Permitted as a patch-release MSRV bump under the security-driven
  exception in [`docs/msrv-policy.md`](docs/msrv-policy.md).
- Replaced `lazy_static` with `std::sync::LazyLock`; dropped the
  `lazy_static` dependency entirely.
- Dropped the unused `time` `macros` feature.
- Moved `regex` from `[dependencies]` to `[dev-dependencies]` (test-only).
- `unsafe_code` is now `forbid`-ed crate-wide via `Cargo.toml` lints,
  matching the existing `#![forbid(unsafe_code)]` in `lib.rs`.
- Env-var-touching tests are now serial via `serial_test` to avoid the
  unsound parallel `env::set_var` race.
- Consolidated 7 GitHub Actions workflows into a single reusable
  `ci.yml` that delegates to `sebastienrousseau/pipelines`.
- Removed the unused `[package.metadata.clippy]` block (the canonical
  enforcement is `[lints.clippy]` + the inner attrs in `src/lib.rs`).
- Absorbed dependabot bumps: `serde 1.0.217 → 1.0.228` (PRs #110, #124),
  `serde_json 1.0.135 → 1.0.140` (#107), `thiserror 2.0.11 → 2.0.18`
  (#106, #126); dev: `assert_cmd 2.0.16 → 2.2.0` (#113, #119),
  `criterion 0.5.1 → 0.8.2` (#127; benches switched from
  `criterion::black_box` to `std::hint::black_box`),
  `regex 1.11.1 → 1.12.3` (#121); workflows: `actions/checkout v4 → v6`
  (#118), `actions/upload-artifact v4 → v7` (#120).

### Fixed

- Hardcoded version assertion in `tests/test_lib.rs` (`0.0.9` → `0.0.10`).
- `build.rs` error message referring to `'fd'` instead of `'dtt'`;
  inline format args (`clippy::uninlined_format_args`).
- Brittle `size_of::<DateTimeError>() == 56` ABI assertion replaced with
  a structural smoke test.
- Stale `unused_results` and `missing_fragment_specifier` lints (the
  latter has been removed from rustc).
- Satisfy clippy 1.96 `map_unwrap_or` lint: 10
  `Result.map(...).unwrap_or(false)` sites rewritten to
  `Result.is_ok_and(...)` in `src/datetime/validate.rs` and `src/lib.rs`.
- SBOM job: `cargo-cyclonedx 0.5.x` writes `dtt-sbom.json`; both
  `cross-platform.yml` and `make sbom` now `mv` it to the conventional
  `dtt-sbom.cdx.json` so the `upload-artifact` step finds it.
- 51 `clippy::uninlined_format_args` fixes in `examples/dtt.rs`,
  `tests/{test_main,test_datetime,test_error}.rs` and `src/main.rs`
  for clippy 1.88 (where the lint is default-warn).

### Removed

- `format_iso8601` — duplicate of `format_rfc3339`.
- `dtt_create_vec!` — duplicate of `vec![]`.
- `lazy_static` dependency.
- 7 per-task GitHub Actions workflow files (consolidated into `ci.yml`).
- ~780 lines of duplicate test modules in `tests/test_datetime.rs`.
- Dead `[package.metadata.clippy]` block in `Cargo.toml`.

[rustsec-time]: https://github.com/sebastienrousseau/dtt/security/dependabot/3

## [0.0.9] - 2025-01

- Earlier history; see git log for details.

[Unreleased]: https://github.com/sebastienrousseau/dtt/compare/v0.0.15...HEAD
[0.0.15]: https://github.com/sebastienrousseau/dtt/compare/v0.0.14...v0.0.15
[0.0.14]: https://github.com/sebastienrousseau/dtt/compare/v0.0.13...v0.0.14
[0.0.13]: https://github.com/sebastienrousseau/dtt/compare/v0.0.12...v0.0.13
[0.0.12]: https://github.com/sebastienrousseau/dtt/compare/v0.0.11...v0.0.12
[0.0.11]: https://github.com/sebastienrousseau/dtt/compare/v0.0.10...v0.0.11
[0.0.10]: https://github.com/sebastienrousseau/dtt/compare/v0.0.9...v0.0.10
[0.0.9]: https://github.com/sebastienrousseau/dtt/releases/tag/v0.0.9
