#![allow(missing_docs)]
#![cfg(feature = "iana-tz")]
// Copyright © 2025 DateTime (DTT) library. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! IANA timezone support behind the `iana-tz` feature (#115).

use dtt::prelude::*;
use time::UtcOffset;

fn utc(s: &str) -> DateTime {
    DateTime::parse(s).unwrap()
}

fn hm(dt: &DateTime) -> (i8, i8) {
    let (h, m, _) = dt.offset().as_hms();
    (h, m)
}

#[test]
fn london_offset_follows_dst() {
    let jan = utc("2024-01-15T12:00:00Z")
        .convert_to_iana("Europe/London")
        .unwrap();
    assert_eq!(hm(&jan), (0, 0));
    let jul = utc("2024-07-15T12:00:00Z")
        .convert_to_iana("Europe/London")
        .unwrap();
    assert_eq!(hm(&jul), (1, 0));
    assert_eq!(jul.hour(), 13);
}

#[test]
fn new_with_tz_iana_uses_the_current_offset() {
    let now = DateTime::new_with_tz_iana("Europe/London").unwrap();
    // Recompute the expected offset for the same instant.
    let expected = DateTime::new()
        .convert_to_iana("Europe/London")
        .unwrap()
        .offset();
    assert_eq!(now.offset(), expected);
    let kolkata = DateTime::new_with_tz_iana("Asia/Kolkata").unwrap();
    assert_eq!(hm(&kolkata), (5, 30));
}

#[test]
fn unknown_zone_is_invalid_timezone() {
    for name in ["Foo/Bar", "", "Europe/", "EST_USA", "europe/london\0"]
    {
        assert_eq!(
            DateTime::new_with_tz_iana(name),
            Err(DateTimeError::InvalidTimezone),
            "{name:?}"
        );
        assert_eq!(
            DateTime::default().convert_to_iana(name),
            Err(DateTimeError::InvalidTimezone),
            "{name:?}"
        );
    }
}

#[test]
fn spring_forward_in_london() {
    // BST starts at 01:00 UTC on 2024-03-31.
    let dt = utc("2024-03-31T01:30:00Z")
        .convert_to_iana("Europe/London")
        .unwrap();
    assert_eq!(
        dt.format_rfc3339().unwrap(),
        "2024-03-31T02:30:00+01:00"
    );
    let before = utc("2024-03-31T00:59:59Z")
        .convert_to_iana("Europe/London")
        .unwrap();
    assert_eq!(
        before.format_rfc3339().unwrap(),
        "2024-03-31T00:59:59Z"
    );
}

#[test]
fn fall_back_in_london_uses_post_transition_offset() {
    // BST ends at 01:00 UTC on 2024-10-27; 01:30 local happens twice.
    let after = utc("2024-10-27T01:30:00Z")
        .convert_to_iana("Europe/London")
        .unwrap();
    assert_eq!(after.format_rfc3339().unwrap(), "2024-10-27T01:30:00Z");
    // The first 01:30 local (00:30 UTC) is still BST.
    let first = utc("2024-10-27T00:30:00Z")
        .convert_to_iana("Europe/London")
        .unwrap();
    assert_eq!(
        first.format_rfc3339().unwrap(),
        "2024-10-27T01:30:00+01:00"
    );
    // At the transition instant itself the new offset applies.
    let edge = utc("2024-10-27T01:00:00Z")
        .convert_to_iana("Europe/London")
        .unwrap();
    assert_eq!(hm(&edge), (0, 0));
}

#[test]
fn conversion_preserves_the_instant() {
    let start = utc("2024-06-01T08:00:00-04:00");
    for zone in [
        "America/New_York",
        "America/Los_Angeles",
        "Asia/Kolkata",
        "Asia/Tokyo",
        "Australia/Eucla",
        "Pacific/Chatham",
        "UTC",
    ] {
        let converted = start.convert_to_iana(zone).unwrap();
        assert_eq!(converted, start, "{zone}");
    }
    let ny = start.convert_to_iana("America/New_York").unwrap();
    assert_eq!(hm(&ny), (-4, 0));
    let est = utc("2024-01-01T12:00:00Z")
        .convert_to_iana("America/New_York")
        .unwrap();
    assert_eq!(hm(&est), (-5, 0));
}

#[test]
fn short_codes_still_resolve_with_feature_on() {
    let dt = utc("2024-07-15T12:00:00Z");
    assert_eq!(
        dt.convert_to_tz("EST_USA").unwrap().offset(),
        UtcOffset::from_hms(-5, 0, 0).unwrap()
    );
    assert_eq!(
        dt.convert_to_tz("IST_INDIA").unwrap().offset(),
        UtcOffset::from_hms(5, 30, 0).unwrap()
    );
}

#[test]
fn far_future_uses_the_zone_rule() {
    // Beyond the last explicit transition the POSIX TZ rule applies.
    let jul = utc("2400-07-15T12:00:00Z")
        .convert_to_iana("Europe/London")
        .unwrap();
    assert_eq!(hm(&jul), (1, 0));
}
