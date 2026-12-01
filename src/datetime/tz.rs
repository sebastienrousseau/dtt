// Copyright © 2025 DateTime (DTT) library.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Static short-code timezone lookup.
//!
//! The codes live in a `const` table scanned linearly: no `HashMap`,
//! no hashing and no lazy initialisation on first use. A `match` on
//! the literals and a sorted slice with `binary_search` were measured
//! too; the scan was as fast as the `match` on hits and keeps the
//! table as one list.

use std::time::{SystemTime, UNIX_EPOCH};
use time::{OffsetDateTime, PrimitiveDateTime, UtcOffset};

/// Builds a `UtcOffset` from whole seconds.
///
/// Every value in [`CODES`] is inside the
/// `±25:59:59` range `time` accepts, so the `UTC` fallback is never
/// taken for a known code; `tests/test_tz_table.rs` pins each code's
/// offset.
const fn offset(seconds: i32) -> UtcOffset {
    match UtcOffset::from_whole_seconds(seconds) {
        Ok(offset) => offset,
        Err(_) => UtcOffset::UTC,
    }
}

/// Hours to seconds, for readable entries.
const H: i32 = 3600;

/// Minutes to seconds, for readable entries.
const M: i32 = 60;

/// Every supported short code and its offset in seconds.
///
/// Several common abbreviations refer to multiple zones in the real
/// world. To avoid silent wrong-answer bugs, ambiguous bare codes
/// (`IST`, `CST`, `EST`) are **not** accepted; callers must use an
/// explicit suffixed form (`IST_INDIA`, `IST_IRELAND`, `IST_ISRAEL`,
/// `CST_USA`, `CST_CHINA`, `EST_USA`, `EST_AUS`). `WADT` is not exposed
/// because its `+08:45` offset corresponds to `ACWST`.
const CODES: [(&str, i32); 24] = [
    ("UTC", 0),
    ("GMT", 0),
    ("EST_USA", -5 * H),
    ("EDT", -4 * H),
    ("CST_USA", -6 * H),
    ("CDT", -5 * H),
    ("MST", -7 * H),
    ("MDT", -6 * H),
    ("PST", -8 * H),
    ("PDT", -7 * H),
    ("CET", H),
    ("CEST", 2 * H),
    ("EET", 2 * H),
    ("EEST", 3 * H),
    ("IST_IRELAND", H),
    ("IST_ISRAEL", 2 * H),
    ("JST", 9 * H),
    ("IST_INDIA", 5 * H + 30 * M),
    ("CST_CHINA", 8 * H),
    ("HKT", 8 * H),
    ("EST_AUS", 10 * H),
    ("AEDT", 11 * H),
    ("AEST", 10 * H),
    ("ACWST", 8 * H + 45 * M),
];

/// Resolves a short timezone code to its offset in seconds.
///
/// A linear scan of 24 entries: string equality compares lengths
/// first, so most entries are skipped without touching their bytes.
fn lookup_seconds(code: &str) -> Option<i32> {
    CODES
        .iter()
        .find(|(name, _)| *name == code)
        .map(|(_, seconds)| *seconds)
}

/// Looks up a short timezone code. Returns `None` for unknown codes.
pub(super) fn lookup(code: &str) -> Option<UtcOffset> {
    lookup_seconds(code).map(offset)
}

/// Returns the current wall-clock time in `offset`.
pub(super) fn now_in(offset: UtcOffset) -> PrimitiveDateTime {
    local_time(SystemTime::now(), offset)
}

/// Returns the wall-clock time of `instant` in `offset`.
///
/// Shifts the Unix timestamp once and converts it to a calendar date,
/// instead of building a UTC date first and then re-offsetting it.
/// Falls back to that two-step conversion for an instant before 1970,
/// which the shifted path does not handle.
fn local_time(
    instant: SystemTime,
    offset: UtcOffset,
) -> PrimitiveDateTime {
    shifted(instant, offset).unwrap_or_else(|| {
        let local = OffsetDateTime::from(instant).to_offset(offset);
        PrimitiveDateTime::new(local.date(), local.time())
    })
}

/// The fast path of [`local_time`]; `None` before the Unix epoch.
fn shifted(
    instant: SystemTime,
    offset: UtcOffset,
) -> Option<PrimitiveDateTime> {
    let since_epoch = instant.duration_since(UNIX_EPOCH).ok()?;
    let seconds = i64::try_from(since_epoch.as_secs()).ok()?
        + i64::from(offset.whole_seconds());
    let local = OffsetDateTime::from_unix_timestamp(seconds)
        .ok()?
        .replace_nanosecond(since_epoch.subsec_nanos())
        .ok()?;
    Some(PrimitiveDateTime::new(local.date(), local.time()))
}

#[cfg(test)]
mod tests {
    use super::{local_time, lookup, now_in, offset};
    use std::time::{Duration, UNIX_EPOCH};
    use time::{OffsetDateTime, PrimitiveDateTime, UtcOffset};

    #[test]
    fn offset_helper_falls_back_to_utc_out_of_range() {
        assert_eq!(offset(26 * 3600), UtcOffset::UTC);
        assert_eq!(offset(3600).whole_seconds(), 3600);
    }

    #[test]
    fn unknown_code_is_none() {
        assert_eq!(lookup("EST"), None);
        assert_eq!(lookup(""), None);
    }

    #[test]
    fn now_in_is_the_current_instant() {
        let off =
            UtcOffset::from_hms(5, 30, 0).unwrap_or(UtcOffset::UTC);
        let before = OffsetDateTime::now_utc();
        let got = now_in(off).assume_offset(off);
        let after = OffsetDateTime::now_utc();
        assert!(before <= got && got <= after);
    }

    #[test]
    fn local_time_matches_two_step_conversion() {
        let off =
            UtcOffset::from_hms(-9, -30, 0).unwrap_or(UtcOffset::UTC);
        let after = UNIX_EPOCH + Duration::new(1_700_000_000, 123);
        let before = UNIX_EPOCH - Duration::new(86_400 * 400, 456);
        for instant in [after, before, UNIX_EPOCH] {
            let want = OffsetDateTime::from(instant).to_offset(off);
            let got = local_time(instant, off);
            assert_eq!(
                got,
                PrimitiveDateTime::new(want.date(), want.time())
            );
        }
    }
}
