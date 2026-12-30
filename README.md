<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

<p align="center">
  <img src="https://cloudcdn.pro/dtt/v1/logos/dtt.svg" alt="DTT logo" width="128" />
</p>

<h1 align="center">DTT</h1>

<p align="center">
  DateTime (DTT) is a Rust library for parsing, validating, manipulating and formatting dates, times and timezones, with round-trip safety and unambiguous timezone codes.
</p>

<p align="center">
  <a href="https://github.com/sebastienrousseau/dtt/actions"><img src="https://img.shields.io/github/actions/workflow/status/sebastienrousseau/dtt/ci.yml?style=for-the-badge&logo=github" alt="Build" height="28" /></a>
  <a href="https://crates.io/crates/dtt"><img src="https://img.shields.io/crates/v/dtt.svg?style=for-the-badge&color=fc8d62&logo=rust" alt="Crates.io" height="28" /></a>
  <a href="https://docs.rs/dtt"><img src="https://img.shields.io/badge/docs.rs-dtt-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" alt="Docs.rs" height="28" /></a>
  <a href="https://codecov.io/gh/sebastienrousseau/dtt"><img src="https://img.shields.io/codecov/c/github/sebastienrousseau/dtt?style=for-the-badge&logo=codecov" alt="Coverage" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/sebastienrousseau/dtt"><img src="https://img.shields.io/ossf-scorecard/github.com/sebastienrousseau/dtt?style=for-the-badge&label=OpenSSF%20Scorecard&logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg?style=for-the-badge" alt="License: MIT OR Apache-2.0" height="28" /></a>
  <a href="https://github.com/sebastienrousseau/dtt/blob/main/docs/msrv-policy.md"><img src="https://img.shields.io/badge/rust-1.89%2B-93450a.svg?style=for-the-badge&logo=rust" alt="Rust 1.89 or later" height="28" /></a>
</p>

---

## Contents

**Getting started**

- [Install](#install): from crates.io
- [Requirements](#requirements): Rust 1.89, platforms
- [Quick Start](#quick-start): parse, convert, format

**The DTT ecosystem**

- [The DTT ecosystem](#the-dtt-ecosystem): the crate and its sites

**Library reference**

- [Capabilities at a glance](#capabilities-at-a-glance): the current surface by theme
- [Ecosystem comparison](#ecosystem-comparison): what has and has not been compared
- [Benchmarks](#benchmarks): measured figures and the budget CI holds
- [Features](#features): design rules, timezone codes, IANA zones
- [Configuration](#configuration): Cargo features
- [Examples](#examples): the API by task

**Operational**

- [When not to use DTT](#when-not-to-use-dtt): limitations
- [Development](#development): make targets, contributing
- [Security](#security): reporting and guarantees
- [Documentation](#documentation): reference docs and troubleshooting
- [Stability guarantees](#stability-guarantees): versioning and minimum Rust
- [License](#license)

---

## Install

```bash
cargo add dtt
```

Or add to `Cargo.toml`:

```toml
[dependencies]
dtt = "0.0.15"
```

[Repology](https://repology.org/project/rust:dtt/versions) tracks which
distributions ship DTT.

---

## Requirements

DTT requires **Rust 1.89.0 or later**, the floor shared by the maintainer's Rust crates. The dependency graph alone needs 1.88.0 (`time = 0.3.47`, which carries the upstream fix for [RUSTSEC stack-exhaustion DoS](https://rustsec.org/) in `time < 0.3.47`).

| Platform | Setup |
|----------|-------|
| **macOS** | `brew install rustup-init && rustup-init -y` |
| **Linux** | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh -s -- -y` |
| **WSL** | Same as Linux, run inside your WSL distribution |
| **Windows** | Download `rustup-init.exe` from [rustup.rs](https://rustup.rs/) |

After install, verify with `rustc --version` (must be ≥ 1.89.0). Upgrade an existing toolchain with `rustup update stable`.

---

## Quick Start

```rust
use dtt::prelude::*;

fn main() -> Result<(), AppError> {
    // Current UTC time
    let now = DateTime::new();
    println!("Current time: {}", now);

    // Parse: strict, offset-required for time-bearing inputs
    let parsed = DateTime::parse("2024-01-15T10:30:00Z")?;
    println!("Parsed: {}", parsed);

    // Round-trip is guaranteed: parse(format(x)) == x
    let s = parsed.format_rfc3339()?;
    assert_eq!(parsed, DateTime::parse(&s)?);

    // Arithmetic
    let next_week = parsed.add_days(7)?;
    let next_year = parsed.add_years(1)?;
    println!("Next week: {next_week}, next year: {next_year}");

    // Timezone conversion (note the explicit USA suffix)
    let est = parsed.convert_to_tz("EST_USA")?;
    println!("In US Eastern: {est}");

    // Validation
    assert!(DateTime::is_valid_iso_8601("2024-01-15T10:30:00Z"));
    assert!(!DateTime::is_valid_year("10000")); // outside time crate range

    Ok(())
}
```

Run the full demo:

```bash
cargo run --example dtt
```

---

## The DTT ecosystem

DTT is one crate, with no companion crates.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [`dtt`](https://crates.io/crates/dtt) | The library | Dates and times in a Rust program |
| [docs.dttlib.com](https://docs.dttlib.com/dtt/index.html) | API documentation of `main` | Reading what the next release holds |
| [dttlib.com](https://dttlib.com/) | The project website | An introduction to DTT |

---

## Capabilities at a glance

| Area | What DTT does |
| :--- | :--- |
| **Parsing** | RFC 3339 with offset, RFC 2822, ISO 8601 calendar, week and ordinal dates, custom format strings |
| **Formatting** | RFC 3339 (also allocation-free into a buffer), ISO 8601 week and ordinal dates, custom format descriptors |
| **Validation** | Components, ranges, leap years, ISO 8601, time strings |
| **Arithmetic** | `add_days`, `add_months`, `add_years` (overflow-checked), business days with pluggable holiday calendars |
| **Comparisons** | `Eq`, `Ord`, `Hash`, all UTC-normalised |
| **Ranges** | `DateTimeRange` with `contains`, `intersects`, `intersection`, `union`, `duration` |
| **Calendar helpers** | `start_of_week`, `end_of_month`, `iso_week`, `iso_year` |
| **Timezone support** | 24 disambiguated abbreviations + custom offsets; IANA zones with DST behind `iana-tz` |
| **Serialization** | `serde` round-trip via canonical RFC 3339 strings |
| **Cross-platform** | macOS, Linux, WSL, Windows |

---

## Ecosystem comparison

DTT has not been measured against `chrono`, `jiff` or other date
libraries, so this README makes no claim about them. DTT is built on the
[`time`](https://crates.io/crates/time) crate, and adds suffixed timezone
codes, business days, ranges and stricter validation on top of it. The
[roadmap](docs/roadmap.md) records why there is no `chrono` compatibility
layer.

---

## Benchmarks

CI fails when parsing an RFC 3339 timestamp takes more than 200 ns on
average ([`tools/bench_regression.sh`](tools/bench_regression.sh)).
Figures recorded for 0.0.15 in the [changelog](CHANGELOG.md):

| Scenario | Mean | Environment |
| :--- | ---: | :--- |
| `format_rfc3339` | 15.4 ns | Apple A18 Pro |
| `format_rfc3339_into` (no allocation) | 12.6 ns | Apple A18 Pro |

Run them on your machine with `make bench`.

---

## Features

### Design rules

Most datetime libraries silently produce wrong answers in surprising places. DTT is designed to **fail loudly** rather than guess:

- **Round-trip safety:** `DateTime::parse(&dt.format_rfc3339()?)? == dt` always holds. No silent date-only truncation.
- **Unambiguous timezones:** `IST` could mean Indian (+05:30), Irish (+01:00), or Israel (+02:00). DTT requires explicit suffixes (`IST_INDIA`, `IST_IRELAND`, `IST_ISRAEL`) so you cannot accidentally use the wrong one.
- **Mixed-sign offsets rejected:** `new_with_custom_offset(5, -30)` returns an error instead of silently producing `+05:30`.
- **Deterministic `Default`:** `DateTime::default()` returns the Unix epoch, not wall-clock time, so tests are reproducible.
- **UTC-normalised equality:** Two `DateTime` values that represent the same instant compare equal regardless of which offset they were stored in.
- **Strict validation:** `is_valid_year` is bounded to the actual `time::Date` range (`-9999..=9999`), so the validator and the builder always agree.

### Supported timezone abbreviations

Common abbreviations are intentionally **disambiguated**. Bare codes like `EST`, `CST`, `IST`, and `WADT` are **not accepted** because they refer to multiple zones in the real world.

| Code | Offset | Region |
|------|-------:|--------|
| `UTC`, `GMT` | +00:00 | Coordinated Universal Time |
| `EST_USA` | −05:00 | US Eastern Standard Time |
| `EDT` | −04:00 | US Eastern Daylight Time |
| `CST_USA` | −06:00 | US Central Standard Time |
| `CDT` | −05:00 | US Central Daylight Time |
| `MST` / `MDT` | −07/−06 | US Mountain |
| `PST` / `PDT` | −08/−07 | US Pacific |
| `CET` / `CEST` | +01/+02 | Central Europe |
| `EET` / `EEST` | +02/+03 | Eastern Europe |
| `IST_IRELAND` | +01:00 | Irish Standard Time |
| `IST_ISRAEL` | +02:00 | Israel Standard Time |
| `IST_INDIA` | +05:30 | Indian Standard Time |
| `JST` | +09:00 | Japan |
| `HKT` | +08:00 | Hong Kong |
| `CST_CHINA` | +08:00 | China Standard Time |
| `EST_AUS` / `AEST` | +10:00 | Australian Eastern |
| `AEDT` | +11:00 | Australian Eastern Daylight |
| `ACWST` | +08:45 | Australian Central Western |

For any other zone, use [`DateTime::new_with_custom_offset(hours, minutes)`](https://docs.rs/dtt/latest/dtt/datetime/struct.DateTime.html#method.new_with_custom_offset).

> **Note:** these short codes are fixed offsets; DST is not applied. Pick the appropriate code (e.g. `EDT` vs `EST_USA`) for the date range you care about, or enable the `iana-tz` feature below.

### IANA timezones with DST (`iana-tz` feature)

```toml
dtt = { version = "0.0.15", features = ["iana-tz"] }
```

```rust
# #[cfg(feature = "iana-tz")]
# fn main() -> Result<(), dtt::error::DateTimeError> {
use dtt::datetime::DateTime;

let winter = DateTime::parse("2024-01-15T12:00:00Z")?.convert_to_iana("Europe/London")?;
let summer = DateTime::parse("2024-07-15T12:00:00Z")?.convert_to_iana("Europe/London")?;
assert_eq!(winter.format_rfc3339()?, "2024-01-15T12:00:00Z");
assert_eq!(summer.format_rfc3339()?, "2024-07-15T13:00:00+01:00");
let now_in_kolkata = DateTime::new_with_tz_iana("Asia/Kolkata")?;
# let _ = now_in_kolkata;
# Ok(())
# }
# #[cfg(not(feature = "iana-tz"))]
# fn main() {}
```

The zone data is embedded (no filesystem access) and the feature is off by default. The DST rules are in [`docs/iana-dst-policy.md`](docs/iana-dst-policy.md).

---

## Configuration

DTT reads no configuration file. Cargo features choose what is compiled in:

| Feature | Default | Effect |
| :--- | :---: | :--- |
| `serde` | on | Serialises a `DateTime` as an RFC 3339 string |
| `iana-tz` | off | IANA zone names with daylight saving, from embedded data |

For the smallest dependency tree, turn the defaults off:

```toml
dtt = { version = "0.0.15", default-features = false }
```

---

## Examples

Runnable programs are in [`examples/`](https://github.com/sebastienrousseau/dtt/tree/main/examples); run one with
`cargo run --example parse`.

### Construction

```rust
use dtt::prelude::*;
use time::UtcOffset;

let now    = DateTime::new();                              // current UTC
let utc    = DateTime::new_with_tz("UTC")?;                // explicit
let mumbai = DateTime::new_with_tz("IST_INDIA")?;          // disambiguated
let custom = DateTime::new_with_custom_offset(5, 30)?;     // +05:30
let exact  = DateTime::from_components(2024, 1, 15, 10, 30, 0, UtcOffset::UTC)?;
let epoch  = DateTime::default();                          // 1970-01-01T00:00:00Z

// Builder pattern
let dt = DateTimeBuilder::new()
    .year(2024).month(1).day(15)
    .hour(10).minute(30).second(0)
    .offset(UtcOffset::UTC)
    .build()?;
# Ok::<(), AppError>(())
```

### Parsing & Formatting

```rust
# use dtt::prelude::*;
let dt1 = DateTime::parse("2024-01-15T10:30:00Z")?;
let dt2 = DateTime::parse("2024-01-15T10:30:00+05:30")?;
let dt3 = DateTime::parse("2024-01-15")?;                  // date-only OK
let week = DateTime::parse("2024-W03-1")?;                 // ISO week date
let ord  = DateTime::parse("2024-015")?;                   // ISO ordinal date
assert_eq!(week, dt3);
assert_eq!(ord, dt3);
assert_eq!(dt3.format_iso_week_date()?, "2024-W03-1");
assert_eq!(dt3.format_iso_ordinal_date()?, "2024-015");

// RFC 2822 (email / HTTP `Date:` headers); RFC zone names such as
// `EST` are accepted here because RFC 2822 fixes their offsets.
let mail = DateTime::parse_rfc2822("Mon, 15 Jan 2024 10:30:00 +0000")?;
assert_eq!(mail, DateTime::parse_rfc2822("15 Jan 24 05:30:00 EST")?);

let custom = DateTime::parse_custom_format(
    "15/01/2024 10:30",
    "[day]/[month]/[year] [hour]:[minute]",
)?;

let s: String = dt1.format_rfc3339()?;
let pretty   = dt1.format("[year]-[month]-[day]")?;
# Ok::<(), AppError>(())
```

### Arithmetic & Calendar Math

```rust
# use dtt::prelude::*;
let dt = DateTime::parse("2024-01-31T00:00:00Z")?;

let next_day  = dt.next_day()?;
let prev_day  = dt.previous_day()?;
let next_week = dt.add_days(7)?;
let next_feb  = dt.add_months(1)?;     // → 2024-02-29 (leap year aware)
let next_year = dt.add_years(1)?;

let monday    = dt.start_of_week()?;
let sunday    = dt.end_of_week()?;
let last_day  = dt.end_of_month()?;
# Ok::<(), AppError>(())
```

### Business Days

```rust
use dtt::prelude::*;

/// Flags 2024-12-25 as a holiday.
struct Christmas;
impl HolidayCalendar for Christmas {
    fn is_holiday(&self, dt: &DateTime) -> bool {
        (dt.year(), dt.month() as u8, dt.day()) == (2024, 12, 25)
    }
}

let fri = DateTime::parse("2024-01-12T09:00:00Z")?;
assert_eq!(fri.next_business_day()?, DateTime::parse("2024-01-15T09:00:00Z")?);
assert_eq!(fri.add_business_days(5)?, DateTime::parse("2024-01-19T09:00:00Z")?);

let tue = DateTime::parse("2024-12-24T09:00:00Z")?;
assert_eq!(tue.next_business_day_in(&Christmas)?, DateTime::parse("2024-12-26T09:00:00Z")?);
# Ok::<(), AppError>(())
```

### Ranges

```rust
use dtt::prelude::*;

let am = DateTimeRange::new(
    DateTime::parse("2024-01-15T09:00:00Z")?,
    DateTime::parse("2024-01-15T12:00:00Z")?,
)?;
let pm = DateTimeRange::new(
    DateTime::parse("2024-01-15T12:00:00Z")?,
    DateTime::parse("2024-01-15T17:00:00Z")?,
)?;
assert!(am.intersects(&pm));                     // bounds are inclusive
assert!(am.contains(&DateTime::parse("2024-01-15T10:00:00Z")?));
let day = am.union(&pm).ok_or(DateTimeError::InvalidRange)?;
assert_eq!(day.duration(), time::Duration::hours(8));
# Ok::<(), AppError>(())
```

### Macros

```rust
use dtt::prelude::*;
use dtt::{dtt_now, dtt_parse, dtt_add_days, dtt_diff, dtt_diff_seconds};

let now = dtt_now!();
let dt  = dtt_parse!("2024-01-15T10:30:00Z")?;
let later = dtt_add_days!(dt, 7)?;

let secs: Option<i64> = dtt_diff_seconds!("1609459200", "1609459230");
assert_eq!(secs, Some(30));
# Ok::<(), AppError>(())
```

---

## When not to use DTT

- **Leap seconds:** the `time` crate does not model them, so neither does DTT.
- **Other calendars:** only the Gregorian calendar is supported.
- **Local wall-clock times in an IANA zone:** DTT converts instants into a
  zone, but cannot yet build an instant from a local time there.
- **Localised output:** month and day names are not translated.
- **Years outside -9999 to 9999** are rejected.

The [roadmap](docs/roadmap.md) says which of these are out of scope for good.

---

## Development

Clone, build, and verify in under a minute on any platform:

```bash
git clone https://github.com/sebastienrousseau/dtt.git
cd dtt

make verify     # fmt-check + lint + test in one command
make help       # full task list
```

The `Makefile` is a thin wrapper around the underlying Cargo commands,
so the equivalent direct invocations also work:

```bash
cargo build                                # build the library
cargo test                                 # run every test
cargo clippy --all-targets -- -D warnings  # lint with strict warnings
cargo fmt --check                          # verify formatting
cargo doc --no-deps --open                 # open API docs in your browser
cargo run --example dtt                    # run the end-to-end demo
cargo bench                                # run criterion benchmarks
```

All commands work identically on macOS, Linux, and WSL. CI exercises
the same matrix on Linux, macOS, **and** Windows on every PR via
[`.github/workflows/cross-platform.yml`](.github/workflows/cross-platform.yml).

### Contributing

Contributions are welcome. Please read [`CONTRIBUTING.md`](CONTRIBUTING.md), in particular, **all commits must be cryptographically signed** (`git commit -S`).

Quick checklist before opening a PR:

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
git commit -S -m "feat(dtt): your conventional commit message"
```

---

**THE ARCHITECT** ᴬ [Sebastien Rousseau](https://sebastienrousseau.com)
**THE ENGINE** ᵞ [EUXIS](https://euxis.co) ᴬ Enterprise Unified Execution Intelligence System

---

## Security

Report a vulnerability privately, as [`SECURITY.md`](SECURITY.md) says, never
in a public issue.

- **Memory safety:** the crate forbids `unsafe` code.
- **Dependencies:** CI runs cargo-audit and cargo-deny on every change, and
  `scripts/dependency-gate.py` fails when a new dependency appears.
- **Releases:** crates.io Trusted Publishing, with no stored registry token.

---

## Documentation

- **API reference:** <https://docs.rs/dtt>
- **Architecture:** [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- **Timezone and DST rules:** [`docs/iana-dst-policy.md`](docs/iana-dst-policy.md)
- **Dependencies and their reasons:** [`docs/DEPENDENCIES.md`](docs/DEPENDENCIES.md)
- **Roadmap:** [`docs/roadmap.md`](docs/roadmap.md)
- **Changelog:** [`CHANGELOG.md`](CHANGELOG.md)
- **Code of conduct:** [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)

### Troubleshooting

| Symptom | Likely cause | Fix |
|---------|--------------|-----|
| `feature 'edition2024' is required` from `time-core` | Rust < 1.88.0 | `rustup update stable` |
| `Err(InvalidTimezone)` for `"EST"`, `"CST"`, `"IST"` | Bare ambiguous codes are rejected by design | Use a suffixed form (e.g. `EST_USA`, `IST_INDIA`) |
| `Err(InvalidFormat)` parsing `"2024-01-01T12:00:00"` | RFC 3339 requires an offset | Append `Z` or `+HH:MM` |
| `Err(InvalidTimezone)` from `new_with_custom_offset(5, -30)` | Mixed-sign offsets are rejected | Pass same-sign components, e.g. `(4, 30)` |
| `Err(InvalidDate)` from `from_components(10000, ...)` | `time::Date` only supports `-9999..=9999` | Use a year inside that range |
| Tests fail with environment-variable race | `cargo test` runs tests in parallel | Already mitigated via `serial_test`; use `cargo test -- --test-threads=1` if you have a custom env-var test |

---

## Stability guarantees

- **API:** DTT follows Semantic Versioning. Until 1.0.0 any release may break
  the API; each break is listed under Breaking in the [changelog](CHANGELOG.md).
- **Minimum Rust:** 1.89.0. It rises only as the
  [MSRV policy](docs/msrv-policy.md) allows, and CI tests every change on it.
- **Output:** parsing what `format_rfc3339` wrote returns the same instant.

---

## License

Dual-licensed under [Apache 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your
option.

**THE ARCHITECT** ᴬ [Sebastien Rousseau](https://sebastienrousseau.com)
**THE ENGINE** ᵞ [EUXIS](https://euxis.co) ᴬ Enterprise Unified Execution Intelligence System
