// Copyright © 2025 DateTime (DTT) library.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Business-day arithmetic with pluggable holiday calendars.
//!
//! A business day is a Monday to Friday that the calendar does not
//! flag as a holiday. Dates are judged in the `DateTime`'s own offset,
//! and the time of day is kept unchanged.
//!
//! # Examples
//!
//! ```
//! use dtt::business::HolidayCalendar;
//! use dtt::datetime::DateTime;
//!
//! /// New Year's Day is a holiday, every year.
//! struct NewYear;
//!
//! impl HolidayCalendar for NewYear {
//!     fn is_holiday(&self, dt: &DateTime) -> bool {
//!         dt.month() == time::Month::January && dt.day() == 1
//!     }
//! }
//!
//! // From Thursday 2026-12-31 the next business day skips New Year's
//! // Day (a Friday) and the weekend.
//! let fri = DateTime::parse("2026-12-31T09:00:00Z")?;
//! let next = fri.next_business_day_in(&NewYear)?;
//! assert_eq!(next.format_rfc3339()?, "2027-01-04T09:00:00Z");
//! # Ok::<(), dtt::error::DateTimeError>(())
//! ```

use crate::datetime::DateTime;
use crate::error::DateTimeError;
use time::Weekday;

/// Decides which weekdays are holidays.
///
/// Weekends are never business days, so an implementation only needs
/// to answer for Monday to Friday.
pub trait HolidayCalendar {
    /// Returns `true` if the date of `dt` (in its own offset) is a
    /// holiday.
    fn is_holiday(&self, dt: &DateTime) -> bool;
}

/// A calendar without holidays: only weekends are skipped.
///
/// # Examples
///
/// ```
/// use dtt::business::{HolidayCalendar, NoHolidays};
/// use dtt::datetime::DateTime;
///
/// assert!(!NoHolidays.is_holiday(&DateTime::default()));
/// ```
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct NoHolidays;

impl HolidayCalendar for NoHolidays {
    fn is_holiday(&self, _dt: &DateTime) -> bool {
        false
    }
}

/// Steps one day at a time in `direction` (+1 or -1) until a business
/// day is reached.
fn step<C: HolidayCalendar + ?Sized>(
    from: &DateTime,
    direction: i64,
    calendar: &C,
) -> Result<DateTime, DateTimeError> {
    let mut current = from.add_days(direction)?;
    while !current.is_business_day_in(calendar) {
        current = current.add_days(direction)?;
    }
    Ok(current)
}

impl DateTime {
    /// Returns `true` if this date is Monday to Friday.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    ///
    /// assert!(DateTime::parse("2024-01-15")?.is_business_day()); // Monday
    /// assert!(!DateTime::parse("2024-01-13")?.is_business_day()); // Saturday
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    #[must_use]
    pub fn is_business_day(&self) -> bool {
        self.is_business_day_in(&NoHolidays)
    }

    /// Returns `true` if this date is Monday to Friday and `calendar`
    /// does not flag it as a holiday.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::business::NoHolidays;
    /// use dtt::datetime::DateTime;
    ///
    /// let mon = DateTime::parse("2024-01-15")?;
    /// assert!(mon.is_business_day_in(&NoHolidays));
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    #[must_use]
    pub fn is_business_day_in<C: HolidayCalendar + ?Sized>(
        &self,
        calendar: &C,
    ) -> bool {
        !matches!(self.weekday(), Weekday::Saturday | Weekday::Sunday)
            && !calendar.is_holiday(self)
    }

    /// Returns the next business day after this one (weekends skipped).
    ///
    /// # Errors
    ///
    /// Returns [`DateTimeError::InvalidDate`] if no business day exists
    /// before the end of the supported date range.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    ///
    /// let fri = DateTime::parse("2024-01-12")?;
    /// assert_eq!(fri.next_business_day()?, DateTime::parse("2024-01-15")?);
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    pub fn next_business_day(&self) -> Result<Self, DateTimeError> {
        step(self, 1, &NoHolidays)
    }

    /// Returns the next business day after this one under `calendar`.
    ///
    /// # Errors
    ///
    /// Returns [`DateTimeError::InvalidDate`] if no business day exists
    /// before the end of the supported date range.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::business::NoHolidays;
    /// use dtt::datetime::DateTime;
    ///
    /// let sat = DateTime::parse("2024-01-13")?;
    /// assert_eq!(sat.next_business_day_in(&NoHolidays)?, DateTime::parse("2024-01-15")?);
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    pub fn next_business_day_in<C: HolidayCalendar + ?Sized>(
        &self,
        calendar: &C,
    ) -> Result<Self, DateTimeError> {
        step(self, 1, calendar)
    }

    /// Returns the previous business day before this one (weekends
    /// skipped).
    ///
    /// # Errors
    ///
    /// Returns [`DateTimeError::InvalidDate`] if no business day exists
    /// after the start of the supported date range.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    ///
    /// let mon = DateTime::parse("2024-01-15")?;
    /// assert_eq!(mon.previous_business_day()?, DateTime::parse("2024-01-12")?);
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    pub fn previous_business_day(&self) -> Result<Self, DateTimeError> {
        step(self, -1, &NoHolidays)
    }

    /// Returns the previous business day before this one under
    /// `calendar`.
    ///
    /// # Errors
    ///
    /// Returns [`DateTimeError::InvalidDate`] if no business day exists
    /// after the start of the supported date range.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::business::NoHolidays;
    /// use dtt::datetime::DateTime;
    ///
    /// let sun = DateTime::parse("2024-01-14")?;
    /// assert_eq!(sun.previous_business_day_in(&NoHolidays)?, DateTime::parse("2024-01-12")?);
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    pub fn previous_business_day_in<C: HolidayCalendar + ?Sized>(
        &self,
        calendar: &C,
    ) -> Result<Self, DateTimeError> {
        step(self, -1, calendar)
    }

    /// Moves `days` business days forward (or backward when negative),
    /// skipping weekends. `0` returns `self` unchanged, even on a
    /// weekend.
    ///
    /// # Errors
    ///
    /// Returns [`DateTimeError::InvalidDate`] if the result would fall
    /// outside the supported date range.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    ///
    /// let mon = DateTime::parse("2024-01-15")?;
    /// assert_eq!(mon.add_business_days(5)?, DateTime::parse("2024-01-22")?);
    /// assert_eq!(mon.add_business_days(-1)?, DateTime::parse("2024-01-12")?);
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    pub fn add_business_days(
        &self,
        days: i64,
    ) -> Result<Self, DateTimeError> {
        self.add_business_days_in(days, &NoHolidays)
    }

    /// Moves `days` business days forward (or backward when negative)
    /// under `calendar`. `0` returns `self` unchanged.
    ///
    /// Each step walks day by day, so the cost grows with `days` plus
    /// the holidays skipped.
    ///
    /// # Errors
    ///
    /// Returns [`DateTimeError::InvalidDate`] if the result would fall
    /// outside the supported date range.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::business::NoHolidays;
    /// use dtt::datetime::DateTime;
    ///
    /// let mon = DateTime::parse("2024-01-15")?;
    /// let t_plus_2 = mon.add_business_days_in(2, &NoHolidays)?;
    /// assert_eq!(t_plus_2, DateTime::parse("2024-01-17")?);
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    pub fn add_business_days_in<C: HolidayCalendar + ?Sized>(
        &self,
        days: i64,
        calendar: &C,
    ) -> Result<Self, DateTimeError> {
        let direction = days.signum();
        let mut current = *self;
        for _ in 0..days.unsigned_abs() {
            current = step(&current, direction, calendar)?;
        }
        Ok(current)
    }
}
