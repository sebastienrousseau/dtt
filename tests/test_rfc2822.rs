#![allow(missing_docs)]
// Copyright © 2025 DateTime (DTT) library. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `DateTime::parse_rfc2822` (#133).

use dtt::prelude::*;
use proptest::prelude::*;
use time::format_description::well_known::Rfc2822;
use time::{Month, OffsetDateTime, UtcOffset};

#[test]
fn parses_full_form() {
    let dt = DateTime::parse_rfc2822("Mon, 15 Jan 2024 10:30:00 +0000")
        .unwrap();
    assert_eq!(dt.year(), 2024);
    assert_eq!(dt.month(), Month::January);
    assert_eq!(dt.day(), 15);
    assert_eq!(dt.hour(), 10);
    assert_eq!(dt.minute(), 30);
    assert_eq!(dt.offset(), UtcOffset::UTC);
}

#[test]
fn weekday_is_optional() {
    let with =
        DateTime::parse_rfc2822("Mon, 15 Jan 2024 10:30:00 +0000")
            .unwrap();
    let without =
        DateTime::parse_rfc2822("15 Jan 2024 10:30:00 +0000").unwrap();
    assert_eq!(with, without);
    assert_eq!(without.day(), 15);
}

#[test]
fn two_digit_year_uses_obs_year_rules() {
    let dt = DateTime::parse_rfc2822("Mon, 15 Jan 24 10:30:00 +0000")
        .unwrap();
    assert_eq!(dt.year(), 2024);
    let old = DateTime::parse_rfc2822("Fri, 15 Jan 99 10:30:00 +0000")
        .unwrap();
    assert_eq!(old.year(), 1999);
}

#[test]
fn obsolete_zone_names_use_rfc_offsets() {
    for (zone, hours) in [
        ("GMT", 0),
        ("UT", 0),
        ("EST", -5),
        ("EDT", -4),
        ("CST", -6),
        ("CDT", -5),
        ("MST", -7),
        ("MDT", -6),
        ("PST", -8),
        ("PDT", -7),
    ] {
        let input = format!("Mon, 15 Jan 2024 10:30:00 {zone}");
        let dt = DateTime::parse_rfc2822(&input).unwrap();
        assert_eq!(
            dt.offset(),
            UtcOffset::from_hms(hours, 0, 0).unwrap(),
            "{zone}"
        );
    }
}

#[test]
fn malformed_input_is_invalid_format() {
    for input in [
        "not a date",
        "",
        "Mon, 32 Jan 2024 10:30:00 +0000",
        "Mon, 15 Foo 2024 10:30:00 +0000",
        "Mon, 15 Jan 2024 25:30:00 +0000",
        "Mon, 15 Jan 2024 10:30:00",
        "2024-01-15T10:30:00Z",
    ] {
        assert_eq!(
            DateTime::parse_rfc2822(input),
            Err(DateTimeError::InvalidFormat),
            "{input:?}"
        );
    }
}

#[test]
fn instant_survives_rfc3339_round_trip() {
    let dt = DateTime::parse_rfc2822("Tue, 16 Jan 2024 01:30:00 +0530")
        .unwrap();
    let rfc3339 = dt.format_rfc3339().unwrap();
    assert_eq!(rfc3339, "2024-01-16T01:30:00+05:30");
    let back = DateTime::parse(&rfc3339).unwrap();
    assert_eq!(back, dt);
    assert_eq!(back.unix_timestamp(), dt.unix_timestamp());
}

/// Parity with `time`: same acceptance, same instant and offset.
fn parity(input: &str) -> Result<(), TestCaseError> {
    let ours = DateTime::parse_rfc2822(input);
    match OffsetDateTime::parse(input, &Rfc2822) {
        Ok(odt) => {
            let dt = ours.unwrap();
            prop_assert_eq!(dt.unix_timestamp(), odt.unix_timestamp());
            prop_assert_eq!(dt.offset(), odt.offset());
        }
        Err(_) => prop_assert!(ours.is_err(), "accepted {:?}", input),
    }
    Ok(())
}

proptest! {
    #[test]
    fn delegation_parity_on_rfc2822_shapes(
        s in "((Mon|Tue|Wed|Thu|Fri|Sat|Sun), )?[0-3]?[0-9] (Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec|Foo) ([12][0-9]{3}|[0-9]{2}) [0-2][0-9]:[0-6][0-9](:[0-6][0-9])? ([+-][0-9]{4}|GMT|UT|EST|PDT|Z|A)"
    ) {
        parity(&s)?;
    }

    #[test]
    fn delegation_parity_on_arbitrary_input(s in "\\PC{0,40}") {
        parity(&s)?;
    }
}
