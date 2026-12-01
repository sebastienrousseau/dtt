#![allow(missing_docs)]
// Copyright © 2025 DateTime (DTT) library. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `DateTime::format_rfc3339_into` (#137): byte-identical to
//! `format_rfc3339`, appends to the buffer, and round-trips.

use dtt::prelude::*;
use proptest::prelude::*;
use time::{Duration, UtcOffset};

fn dt(
    ymd: (i32, u8, u8),
    hms: (u8, u8, u8),
    nanos: i64,
    offset: UtcOffset,
) -> DateTime {
    let base = DateTime::from_components(
        ymd.0, ymd.1, ymd.2, hms.0, hms.1, hms.2, offset,
    )
    .unwrap();
    (base + Duration::nanoseconds(nanos)).unwrap()
}

fn into_string(value: &DateTime) -> Result<String, DateTimeError> {
    let mut out = String::new();
    value.format_rfc3339_into(&mut out).map(|()| out)
}

#[test]
fn matches_format_rfc3339_on_fixed_cases() {
    let minus_half = UtcOffset::from_hms(0, -30, 0).unwrap();
    let plus = UtcOffset::from_hms(5, 45, 0).unwrap();
    let minus = UtcOffset::from_hms(-23, -59, 0).unwrap();
    for (value, expected) in [
        (
            dt((2024, 1, 15), (10, 30, 0), 0, UtcOffset::UTC),
            "2024-01-15T10:30:00Z",
        ),
        (
            dt((1, 2, 3), (4, 5, 6), 120_000_000, plus),
            "0001-02-03T04:05:06.12+05:45",
        ),
        (
            dt((9999, 12, 31), (23, 59, 59), 999_999_999, minus),
            "9999-12-31T23:59:59.999999999-23:59",
        ),
        (
            dt((0, 1, 1), (0, 0, 0), 1, minus_half),
            "0000-01-01T00:00:00.000000001-00:30",
        ),
    ] {
        assert_eq!(into_string(&value).unwrap(), expected);
        assert_eq!(value.format_rfc3339().unwrap(), expected);
    }
}

#[test]
fn appends_to_existing_content() {
    let mut out = String::from("ts=");
    let value = dt((2024, 1, 15), (10, 30, 0), 0, UtcOffset::UTC);
    value.format_rfc3339_into(&mut out).unwrap();
    out.push(';');
    value.format_rfc3339_into(&mut out).unwrap();
    assert_eq!(out, "ts=2024-01-15T10:30:00Z;2024-01-15T10:30:00Z");
}

#[test]
fn unrepresentable_values_error_like_format_rfc3339() {
    let negative_year = dt((-1, 1, 1), (0, 0, 0), 0, UtcOffset::UTC);
    let seconds_offset = dt(
        (2024, 1, 1),
        (0, 0, 0),
        0,
        UtcOffset::from_hms(1, 0, 30).unwrap(),
    );
    let wide_offset = dt(
        (2024, 1, 1),
        (0, 0, 0),
        0,
        UtcOffset::from_hms(25, 0, 0).unwrap(),
    );
    for value in [negative_year, seconds_offset, wide_offset] {
        let mut out = String::from("keep");
        assert_eq!(
            value.format_rfc3339_into(&mut out),
            Err(DateTimeError::InvalidFormat)
        );
        assert_eq!(out, "keep", "nothing written on error");
        assert!(value.format_rfc3339().is_err());
    }
}

#[test]
fn writer_errors_are_reported() {
    struct Full;
    impl std::fmt::Write for Full {
        fn write_str(&mut self, _: &str) -> std::fmt::Result {
            Err(std::fmt::Error)
        }
    }
    let value = DateTime::default();
    assert_eq!(
        value.format_rfc3339_into(&mut Full),
        Err(DateTimeError::InvalidFormat)
    );
}

proptest! {
    /// Byte-identical to `format_rfc3339`, and the output parses back
    /// to an equal value, across years, nanoseconds and offsets.
    #[test]
    fn into_matches_and_round_trips(
        year in 0i32..=9999,
        month in 1u8..=12,
        day in 1u8..=28,
        hour in 0u8..=23,
        minute in 0u8..=59,
        second in 0u8..=59,
        nanos in prop_oneof![Just(0i64), 0i64..1_000_000_000],
        offset_minutes in -(23 * 60 + 59)..=(23 * 60 + 59),
    ) {
        let offset =
            UtcOffset::from_whole_seconds(offset_minutes * 60).unwrap();
        let base = DateTime::from_components(
            year, month, day, hour, minute, second, offset,
        )
        .unwrap();
        let value = match base + Duration::nanoseconds(nanos) {
            Ok(v) if v.year() <= 9999 => v,
            _ => base,
        };
        let mut out = String::new();
        value.format_rfc3339_into(&mut out).unwrap();
        prop_assert_eq!(&out, &value.format_rfc3339().unwrap());
        prop_assert_eq!(DateTime::parse(&out).unwrap(), value);
    }
}
