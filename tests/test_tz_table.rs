#![allow(missing_docs)]
// Copyright © 2025 DateTime (DTT) library. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Pins every short timezone code to the offset it resolved to in
//! v0.0.14, so the static lookup table cannot drift (#138).

use dtt::prelude::*;
use time::UtcOffset;

/// `(code, total offset in seconds)` as shipped in v0.0.14.
const EXPECTED: [(&str, i32); 24] = [
    ("UTC", 0),
    ("GMT", 0),
    ("EST_USA", -5 * 3600),
    ("EDT", -4 * 3600),
    ("CST_USA", -6 * 3600),
    ("CDT", -5 * 3600),
    ("MST", -7 * 3600),
    ("MDT", -6 * 3600),
    ("PST", -8 * 3600),
    ("PDT", -7 * 3600),
    ("CET", 3600),
    ("CEST", 2 * 3600),
    ("EET", 2 * 3600),
    ("EEST", 3 * 3600),
    ("IST_IRELAND", 3600),
    ("IST_ISRAEL", 2 * 3600),
    ("JST", 9 * 3600),
    ("IST_INDIA", 5 * 3600 + 30 * 60),
    ("CST_CHINA", 8 * 3600),
    ("HKT", 8 * 3600),
    ("EST_AUS", 10 * 3600),
    ("AEDT", 11 * 3600),
    ("AEST", 10 * 3600),
    ("ACWST", 8 * 3600 + 45 * 60),
];

#[test]
fn every_short_code_resolves_to_its_v0014_offset() {
    let base = DateTime::from_components(
        2024,
        1,
        15,
        10,
        30,
        0,
        UtcOffset::UTC,
    )
    .unwrap();
    for (code, secs) in EXPECTED {
        let converted = base.convert_to_tz(code).unwrap();
        assert_eq!(
            converted.offset().whole_seconds(),
            secs,
            "convert_to_tz({code})"
        );
        assert_eq!(converted, base, "same instant for {code}");
        let now = DateTime::new_with_tz(code).unwrap();
        assert_eq!(
            now.offset().whole_seconds(),
            secs,
            "new_with_tz({code})"
        );
    }
}

#[test]
fn unknown_and_ambiguous_codes_are_rejected() {
    let base = DateTime::default();
    for code in [
        "",
        "EST",
        "CST",
        "IST",
        "WADT",
        "utc",
        "Utc",
        "UTC ",
        " UTC",
        "ZZZ",
        "AAAA",
        "ZZZZZZZZZZZZ",
        "EST_USA\0",
    ] {
        assert_eq!(
            base.convert_to_tz(code),
            Err(DateTimeError::InvalidTimezone),
            "convert_to_tz({code:?})"
        );
        assert_eq!(
            DateTime::new_with_tz(code),
            Err(DateTimeError::InvalidTimezone),
            "new_with_tz({code:?})"
        );
    }
}
