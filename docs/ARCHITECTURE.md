<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Architecture

How DTT is put together, for contributors. The [README](../README.md)
says how to use it.

## The data

`DateTime` holds two values: a `time::PrimitiveDateTime` (the local date
and time) and a `time::UtcOffset`. It owns nothing on the heap, and
arithmetic returns a new value. Equality, ordering and hashing compare
the instant in UTC, so the same moment stored with two offsets is equal.

Everything else is a plain function over that type, or a small type built
from it: `DateTimeRange` is two `DateTime` bounds, both inclusive, and
`HolidayCalendar` is a trait with one method.

## The modules

| Path | Holds |
| :--- | :--- |
| `src/datetime/mod.rs` | `DateTime`: construction, arithmetic, calendar helpers, comparison |
| `src/datetime/builder.rs` | `DateTimeBuilder` |
| `src/datetime/rfc3339.rs`, `rfc2822.rs`, `iso8601.rs` | One parser and formatter per standard |
| `src/datetime/tz.rs` | The table of fixed-offset timezone codes |
| `src/datetime/iana.rs` | IANA zones, only with the `iana-tz` feature |
| `src/datetime/validate.rs` | The `is_valid_*` functions |
| `src/business.rs` | Business days and `HolidayCalendar` |
| `src/range.rs` | `DateTimeRange` |
| `src/error.rs` | `DateTimeError` and `AppError` |
| `src/macros.rs` | The `dtt_*` macros |

## Rules the code keeps

- **Fail rather than guess.** An ambiguous timezone code, a mixed-sign
  offset or a time without an offset is an error.
- **Round trips.** Parsing what `format_rfc3339` wrote returns the same
  instant; `tests/test_properties.rs` checks it on generated values.
- **No `unsafe`.** The crate forbids it.
- **No reads from the machine's timezone files.** IANA data is compiled
  in, so results are the same on every platform. The
  [DST policy](iana-dst-policy.md) has the rules.

## The documentation site

`tools/docs-site.sh` builds the API documentation and
`tools/workers-site.sh` adds redirects and security headers. The
`Docs` workflow deploys the result to docs.dttlib.com.
