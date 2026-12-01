// Copyright © 2025 DateTime (DTT) library.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! ISO 8601 week dates (`YYYY-Www-D`) and ordinal dates (`YYYY-DDD`).

use super::DateTime;
use crate::error::DateTimeError;
use time::format_description::well_known::Iso8601;
use time::Date;

/// Parses a date-only input in any of the three ISO 8601 date forms.
///
/// `time`'s `Iso8601` parser accepts calendar (`2024-01-15`), week
/// (`2024-W03-1`) and ordinal (`2024-015`) dates, and rejects weeks or
/// days that do not exist in the year. The three forms cannot be
/// confused: a calendar date is `YYYY-MM-DD`
/// (two 2-digit groups), a week date has a `W` after the year, and an
/// ordinal date is a single 3-digit group (`YYYY-DDD`). Inputs that
/// carry a time component (`T` or a space) are rejected so a datetime
/// without an offset is never silently truncated to midnight.
pub(super) fn parse_date_only(input: &str) -> Option<Date> {
    if input.contains('T') || input.contains(' ') {
        return None;
    }
    Date::parse(input, &Iso8601::DATE).ok()
}

/// Rejects years an ISO 8601 basic four-digit year cannot hold.
fn four_digit_year(year: i32) -> Result<i32, DateTimeError> {
    if (0..=9999).contains(&year) {
        Ok(year)
    } else {
        Err(DateTimeError::InvalidFormat)
    }
}

impl DateTime {
    /// Formats the date as an ISO 8601 week date, `YYYY-Www-D`.
    ///
    /// The year is the ISO week-numbering year ([`DateTime::iso_year`]),
    /// which differs from the calendar year for a few days around
    /// 1 January. The weekday runs from `1` (Monday) to `7` (Sunday).
    /// The local date of the value's own offset is used, and the output
    /// parses back with [`DateTime::parse`].
    ///
    /// # Errors
    ///
    /// Returns [`DateTimeError::InvalidFormat`] if the ISO year is
    /// outside `0..=9999`.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    ///
    /// let dt = DateTime::parse("2022-01-01")?;
    /// assert_eq!(dt.format_iso_week_date()?, "2021-W52-6");
    /// assert_eq!(DateTime::parse("2021-W52-6")?, dt);
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    pub fn format_iso_week_date(
        &self,
    ) -> Result<String, DateTimeError> {
        let (year, week, weekday) =
            self.datetime.date().to_iso_week_date();
        let year = four_digit_year(year)?;
        Ok(format!(
            "{year:04}-W{week:02}-{}",
            weekday.number_from_monday()
        ))
    }

    /// Formats the date as an ISO 8601 ordinal date, `YYYY-DDD`.
    ///
    /// The local date of the value's own offset is used, and the output
    /// parses back with [`DateTime::parse`].
    ///
    /// # Errors
    ///
    /// Returns [`DateTimeError::InvalidFormat`] if the year is outside
    /// `0..=9999`.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    ///
    /// let dt = DateTime::parse("2024-12-31")?;
    /// assert_eq!(dt.format_iso_ordinal_date()?, "2024-366");
    /// assert_eq!(DateTime::parse("2024-366")?, dt);
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    pub fn format_iso_ordinal_date(
        &self,
    ) -> Result<String, DateTimeError> {
        let year = four_digit_year(self.year())?;
        Ok(format!("{year:04}-{:03}", self.ordinal()))
    }
}
