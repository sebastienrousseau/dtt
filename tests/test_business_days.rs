#![allow(missing_docs)]
// Copyright © 2025 DateTime (DTT) library. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Business-day arithmetic and holiday calendars (#134).

use dtt::business::{HolidayCalendar, NoHolidays};
use dtt::prelude::*;
use proptest::prelude::*;
use time::{Month, UtcOffset, Weekday};

fn day(y: i32, m: u8, d: u8) -> DateTime {
    DateTime::from_components(y, m, d, 9, 30, 0, UtcOffset::UTC)
        .unwrap()
}

/// Flags exactly one date as a holiday.
struct OneHoliday(i32, Month, u8);

impl HolidayCalendar for OneHoliday {
    fn is_holiday(&self, dt: &DateTime) -> bool {
        (dt.year(), dt.month(), dt.day()) == (self.0, self.1, self.2)
    }
}

/// Every weekday of one year is a holiday.
struct WholeYear(i32);

impl HolidayCalendar for WholeYear {
    fn is_holiday(&self, dt: &DateTime) -> bool {
        dt.year() == self.0
    }
}

#[test]
fn friday_to_monday() {
    let fri = day(2024, 1, 12);
    assert_eq!(fri.weekday(), Weekday::Friday);
    let next = fri.next_business_day().unwrap();
    assert_eq!(next, day(2024, 1, 15));
    assert_eq!(next.weekday(), Weekday::Monday);
    assert_eq!((next.hour(), next.minute()), (9, 30));
}

#[test]
fn saturday_to_monday() {
    let sat = day(2024, 1, 13);
    assert_eq!(sat.next_business_day().unwrap(), day(2024, 1, 15));
    assert!(!sat.is_business_day());
    assert!(day(2024, 1, 15).is_business_day());
}

#[test]
fn holiday_monday_is_skipped() {
    let cal = OneHoliday(2024, Month::January, 15);
    let fri = day(2024, 1, 12);
    assert_eq!(
        fri.next_business_day_in(&cal).unwrap(),
        day(2024, 1, 16)
    );
    assert!(!day(2024, 1, 15).is_business_day_in(&cal));
    assert_eq!(
        day(2024, 1, 16).previous_business_day_in(&cal).unwrap(),
        fri
    );
}

#[test]
fn add_five_business_days_is_one_week() {
    let mon = day(2024, 1, 15);
    assert_eq!(mon.add_business_days(5).unwrap(), day(2024, 1, 22));
    assert_eq!(
        mon.add_business_days_in(5, &NoHolidays).unwrap(),
        day(2024, 1, 22)
    );
}

#[test]
fn minus_one_from_monday_is_friday() {
    let mon = day(2024, 1, 15);
    assert_eq!(mon.add_business_days(-1).unwrap(), day(2024, 1, 12));
    assert_eq!(mon.previous_business_day().unwrap(), day(2024, 1, 12));
}

#[test]
fn zero_returns_self() {
    let sat = day(2024, 1, 13);
    assert_eq!(sat.add_business_days(0).unwrap(), sat);
}

#[test]
fn crossing_year_boundary_with_custom_calendar() {
    // Every day of 2025 is a holiday: from the last business day of
    // 2024 the next one is in 2026.
    let cal = WholeYear(2025);
    let dt = day(2024, 12, 31);
    let next = dt.next_business_day_in(&cal).unwrap();
    assert_eq!(next, day(2026, 1, 1));
    let back = next.previous_business_day_in(&cal).unwrap();
    assert_eq!(back, dt);
}

#[test]
fn edges_of_supported_range_error_instead_of_panicking() {
    let last = day(9999, 12, 31);
    assert_eq!(
        last.next_business_day(),
        Err(DateTimeError::InvalidDate)
    );
    assert_eq!(
        last.add_business_days(i64::MAX),
        Err(DateTimeError::InvalidDate)
    );
    let first = day(-9999, 1, 1);
    assert_eq!(
        first.add_business_days(i64::MIN),
        Err(DateTimeError::InvalidDate)
    );
    // A calendar where nothing is a business day ends at the edge.
    struct Never;
    impl HolidayCalendar for Never {
        fn is_holiday(&self, _: &DateTime) -> bool {
            true
        }
    }
    assert_eq!(
        day(9990, 1, 1).next_business_day_in(&Never),
        Err(DateTimeError::InvalidDate)
    );
}

#[test]
fn hundred_business_days_is_twenty_weeks() {
    let mon = day(2024, 1, 15);
    assert_eq!(
        mon.add_business_days(100).unwrap(),
        mon.add_days(140).unwrap()
    );
}

proptest! {
    /// With no holidays, `add_business_days` agrees with stepping one
    /// business day at a time, lands on a business day, and `-n`
    /// undoes `n` from a business day.
    #[test]
    fn matches_stepwise(start in 0i64..3000, n in -60i64..=60) {
        let dt = day(2020, 1, 1).add_days(start).unwrap();
        let fast = dt.add_business_days(n).unwrap();
        let mut slow = dt;
        for _ in 0..n.unsigned_abs() {
            slow = if n > 0 {
                slow.next_business_day().unwrap()
            } else {
                slow.previous_business_day().unwrap()
            };
        }
        prop_assert_eq!(fast, slow);
        if n != 0 {
            prop_assert!(fast.is_business_day());
        }
        if dt.is_business_day() {
            prop_assert_eq!(fast.add_business_days(-n).unwrap(), dt);
        }
    }
}
