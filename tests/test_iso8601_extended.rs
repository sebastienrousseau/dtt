#![allow(missing_docs)]
// Copyright © 2025 DateTime (DTT) library. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! ISO 8601 week-date and ordinal-date parsing and formatting (#135).

use dtt::prelude::*;
use proptest::prelude::*;
use time::{Month, UtcOffset};

fn ymd(dt: &DateTime) -> (i32, Month, u8) {
    (dt.year(), dt.month(), dt.day())
}

#[test]
fn parses_week_date() {
    let dt = DateTime::parse("2024-W03-1").unwrap();
    assert_eq!(ymd(&dt), (2024, Month::January, 15));
    assert_eq!((dt.hour(), dt.minute(), dt.second()), (0, 0, 0));
    assert_eq!(dt.offset(), UtcOffset::UTC);
}

#[test]
fn parses_ordinal_date() {
    let dt = DateTime::parse("2024-015").unwrap();
    assert_eq!(ymd(&dt), (2024, Month::January, 15));
    let leap = DateTime::parse("2024-366").unwrap();
    assert_eq!(ymd(&leap), (2024, Month::December, 31));
}

#[test]
fn week_date_at_year_boundary() {
    let dt =
        DateTime::from_components(2022, 1, 1, 12, 0, 0, UtcOffset::UTC)
            .unwrap();
    assert_eq!(dt.iso_year(), 2021);
    assert_eq!(dt.iso_week(), 52);
    assert_eq!(dt.format_iso_week_date().unwrap(), "2021-W52-6");
    assert_eq!(dt.format_iso_ordinal_date().unwrap(), "2022-001");
    let back = DateTime::parse("2021-W52-6").unwrap();
    assert_eq!(ymd(&back), (2022, Month::January, 1));
}

#[test]
fn rejects_invalid_week_and_ordinal() {
    for input in [
        "2024-W54-1",
        "2024-W53-1", // 2024 has 52 ISO weeks
        "2024-W00-1",
        "2024-W03-0",
        "2024-W03-8",
        "2024-400",
        "2023-366",
        "2024-000",
        "2024-W03-1T10:00:00", // no offset: not RFC 3339
    ] {
        assert_eq!(
            DateTime::parse(input),
            Err(DateTimeError::InvalidFormat),
            "{input}"
        );
        assert!(!DateTime::is_valid_iso_8601(input), "{input}");
    }
}

#[test]
fn calendar_and_rfc3339_forms_still_parse() {
    let cal = DateTime::parse("2024-01-15").unwrap();
    assert_eq!(ymd(&cal), (2024, Month::January, 15));
    let rfc = DateTime::parse("2024-01-15T10:30:00Z").unwrap();
    assert_eq!(rfc.hour(), 10);
}

#[test]
fn formatting_uses_the_local_date_of_the_offset() {
    // 2024-01-14T23:30:00-05:00 is a Sunday locally (week 2, day 7).
    let dt = DateTime::parse("2024-01-14T23:30:00-05:00").unwrap();
    assert_eq!(dt.format_iso_week_date().unwrap(), "2024-W02-7");
    assert_eq!(dt.format_iso_ordinal_date().unwrap(), "2024-014");
}

#[test]
fn years_outside_four_digits_are_rejected_by_formatters() {
    let dt =
        DateTime::from_components(-1, 6, 1, 0, 0, 0, UtcOffset::UTC)
            .unwrap();
    assert_eq!(
        dt.format_iso_week_date(),
        Err(DateTimeError::InvalidFormat)
    );
    assert_eq!(
        dt.format_iso_ordinal_date(),
        Err(DateTimeError::InvalidFormat)
    );
    // 0000-01-01 belongs to ISO year -1.
    let edge =
        DateTime::from_components(0, 1, 1, 0, 0, 0, UtcOffset::UTC)
            .unwrap();
    assert_eq!(
        edge.format_iso_week_date(),
        Err(DateTimeError::InvalidFormat)
    );
    assert_eq!(edge.format_iso_ordinal_date().unwrap(), "0000-001");
}

proptest! {
    /// Both forms round-trip through `DateTime::parse` to the same
    /// calendar date, for every date whose ISO year has four digits.
    #[test]
    fn week_and_ordinal_round_trip(
        year in 1i32..=9998,
        ordinal in 1u16..=365,
        hour in 0u8..=23,
    ) {
        let start = DateTime::from_components(
            year, 1, 1, hour, 0, 0, UtcOffset::UTC,
        )
        .unwrap();
        let dt = start.add_days(i64::from(ordinal) - 1).unwrap();

        let week = dt.format_iso_week_date().unwrap();
        prop_assert!(week.len() == 10 && &week[4..6] == "-W");
        prop_assert_eq!(ymd(&DateTime::parse(&week).unwrap()), ymd(&dt));

        let ord = dt.format_iso_ordinal_date().unwrap();
        prop_assert_eq!(ord.len(), 8);
        prop_assert_eq!(ymd(&DateTime::parse(&ord).unwrap()), ymd(&dt));
        prop_assert!(DateTime::is_valid_iso_8601(&week));
        prop_assert!(DateTime::is_valid_iso_8601(&ord));
    }
}
