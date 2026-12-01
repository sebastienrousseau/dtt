#![allow(missing_docs)]
// Copyright © 2025 DateTime (DTT) library. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `DateTimeRange` (#132).

use dtt::prelude::*;
use dtt::range::DateTimeRange;
use proptest::prelude::*;
use time::{Duration, UtcOffset};

fn at(day: u8, hour: u8) -> DateTime {
    DateTime::from_components(2024, 1, day, hour, 0, 0, UtcOffset::UTC)
        .unwrap()
}

fn range(a: (u8, u8), b: (u8, u8)) -> DateTimeRange {
    DateTimeRange::new(at(a.0, a.1), at(b.0, b.1)).unwrap()
}

#[test]
fn new_keeps_bounds() {
    let r = range((1, 0), (2, 0));
    assert_eq!(r.start(), at(1, 0));
    assert_eq!(r.end(), at(2, 0));
    // A single instant is a valid range.
    let point = range((1, 0), (1, 0));
    assert_eq!(point.duration(), Duration::ZERO);
}

#[test]
fn new_rejects_reversed_bounds() {
    assert_eq!(
        DateTimeRange::new(at(2, 0), at(1, 0)),
        Err(DateTimeError::InvalidRange)
    );
}

#[test]
fn bounds_compare_by_instant_not_offset() {
    let utc = at(1, 12);
    let ahead = utc.convert_to_tz("JST").unwrap(); // same instant
    let r = DateTimeRange::new(ahead, utc).unwrap();
    assert_eq!(r.duration(), Duration::ZERO);
}

#[test]
fn intersects() {
    let a = range((1, 0), (3, 0));
    assert!(a.intersects(&range((2, 0), (4, 0))));
    assert!(a.intersects(&range((3, 0), (4, 0)))); // touching
    assert!(a.intersects(&range((1, 6), (2, 0)))); // inside
    assert!(!a.intersects(&range((4, 0), (5, 0))));
    assert!(!range((4, 0), (5, 0)).intersects(&a));
}

#[test]
fn intersection() {
    let a = range((1, 0), (3, 0));
    assert_eq!(
        a.intersection(&range((2, 0), (4, 0))),
        Some(range((2, 0), (3, 0)))
    );
    let touch = a.intersection(&range((3, 0), (4, 0))).unwrap();
    assert_eq!(touch.start(), touch.end());
    assert_eq!(touch.start(), at(3, 0));
    assert_eq!(a.intersection(&range((4, 0), (5, 0))), None);
}

#[test]
fn contains_is_inclusive() {
    let r = range((1, 0), (3, 0));
    assert!(r.contains(&at(1, 0)));
    assert!(r.contains(&at(2, 5)));
    assert!(r.contains(&at(3, 0)));
    assert!(!r.contains(&at(3, 1)));
    assert!(
        !r.contains(&(at(1, 0) - Duration::nanoseconds(1)).unwrap())
    );
}

#[test]
fn union() {
    let a = range((1, 0), (3, 0));
    assert_eq!(
        a.union(&range((2, 0), (4, 0))),
        Some(range((1, 0), (4, 0)))
    );
    assert_eq!(
        a.union(&range((3, 0), (5, 0))),
        Some(range((1, 0), (5, 0)))
    );
    assert_eq!(a.union(&range((3, 1), (5, 0))), None);
}

#[test]
fn duration_is_end_minus_start() {
    let r = range((1, 6), (3, 18));
    assert_eq!(r.duration(), Duration::hours(60));
}

proptest! {
    /// The set operations agree with the definitions on instants.
    #[test]
    fn set_laws(a in 0i64..1000, b in 0i64..1000, c in 0i64..1000, d in 0i64..1000, p in 0i64..1000) {
        let base = at(1, 0);
        let t = |m: i64| (base + Duration::minutes(m)).unwrap();
        let r1 = DateTimeRange::new(t(a.min(b)), t(a.max(b))).unwrap();
        let r2 = DateTimeRange::new(t(c.min(d)), t(c.max(d))).unwrap();
        let overlap = a.min(b).max(c.min(d)) <= a.max(b).min(c.max(d));

        prop_assert_eq!(r1.intersects(&r2), overlap);
        prop_assert_eq!(r1.intersects(&r2), r2.intersects(&r1));
        prop_assert_eq!(r1.intersection(&r2), r2.intersection(&r1));
        prop_assert_eq!(r1.union(&r2), r2.union(&r1));
        prop_assert_eq!(r1.intersection(&r2).is_some(), overlap);
        prop_assert_eq!(r1.union(&r2).is_some(), overlap);
        let point = t(p);
        if let Some(i) = r1.intersection(&r2) {
            prop_assert_eq!(i.contains(&point), r1.contains(&point) && r2.contains(&point));
        }
        if let Some(u) = r1.union(&r2) {
            prop_assert_eq!(u.contains(&point), r1.contains(&point) || r2.contains(&point));
        }
        prop_assert_eq!(r1.duration(), Duration::minutes(a.max(b) - a.min(b)));
    }
}
