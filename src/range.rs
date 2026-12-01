// Copyright © 2025 DateTime (DTT) library.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Closed datetime ranges.
//!
//! A [`DateTimeRange`](crate::range::DateTimeRange) is the set of
//! instants from `start` to `end`, **both bounds included**, matching
//! [`DateTime::is_within_range`](crate::datetime::DateTime::is_within_range).
//! Bounds compare by absolute instant, so a range may mix offsets.
//!
//! # Examples
//!
//! ```
//! use dtt::datetime::DateTime;
//! use dtt::range::DateTimeRange;
//!
//! let morning = DateTimeRange::new(
//!     DateTime::parse("2024-01-15T09:00:00Z")?,
//!     DateTime::parse("2024-01-15T12:00:00Z")?,
//! )?;
//! let lunch = DateTimeRange::new(
//!     DateTime::parse("2024-01-15T12:00:00Z")?,
//!     DateTime::parse("2024-01-15T13:00:00Z")?,
//! )?;
//! assert!(morning.intersects(&lunch)); // they share 12:00:00
//! let day = morning.union(&lunch).ok_or(dtt::error::DateTimeError::InvalidRange)?;
//! assert_eq!(day.duration(), time::Duration::hours(4));
//! # Ok::<(), dtt::error::DateTimeError>(())
//! ```

use crate::datetime::DateTime;
use crate::error::DateTimeError;
use time::Duration;

/// A closed interval of instants, `start <= end`, bounds inclusive.
///
/// Equality and hashing follow [`DateTime`]: two ranges are equal when
/// their bounds are the same instants, whatever offsets they carry.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct DateTimeRange {
    /// First instant in the range.
    start: DateTime,
    /// Last instant in the range.
    end: DateTime,
}

impl DateTimeRange {
    /// Creates the range from `start` to `end`, both included.
    ///
    /// `start == end` is allowed and yields a single-instant range.
    ///
    /// # Errors
    ///
    /// Returns [`DateTimeError::InvalidRange`] if `start` is later
    /// than `end`.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    /// use dtt::error::DateTimeError;
    /// use dtt::range::DateTimeRange;
    ///
    /// let a = DateTime::parse("2024-01-01T00:00:00Z")?;
    /// let b = DateTime::parse("2024-01-02T00:00:00Z")?;
    /// assert!(DateTimeRange::new(a, b).is_ok());
    /// assert_eq!(DateTimeRange::new(b, a), Err(DateTimeError::InvalidRange));
    /// # Ok::<(), DateTimeError>(())
    /// ```
    pub fn new(
        start: DateTime,
        end: DateTime,
    ) -> Result<Self, DateTimeError> {
        if start > end {
            return Err(DateTimeError::InvalidRange);
        }
        Ok(Self { start, end })
    }

    /// Returns the first instant of the range.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    /// use dtt::range::DateTimeRange;
    ///
    /// let a = DateTime::parse("2024-01-01T00:00:00Z")?;
    /// let r = DateTimeRange::new(a, a)?;
    /// assert_eq!(r.start(), a);
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    #[must_use]
    pub const fn start(&self) -> DateTime {
        self.start
    }

    /// Returns the last instant of the range.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    /// use dtt::range::DateTimeRange;
    ///
    /// let a = DateTime::parse("2024-01-01T00:00:00Z")?;
    /// let r = DateTimeRange::new(a, a)?;
    /// assert_eq!(r.end(), a);
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    #[must_use]
    pub const fn end(&self) -> DateTime {
        self.end
    }

    /// Returns `true` if `start <= point <= end`.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    /// use dtt::range::DateTimeRange;
    ///
    /// let a = DateTime::parse("2024-01-01T00:00:00Z")?;
    /// let b = DateTime::parse("2024-01-02T00:00:00Z")?;
    /// let r = DateTimeRange::new(a, b)?;
    /// assert!(r.contains(&a) && r.contains(&b));
    /// assert!(!r.contains(&DateTime::parse("2024-01-02T00:00:01Z")?));
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    #[must_use]
    pub fn contains(&self, point: &DateTime) -> bool {
        self.start <= *point && *point <= self.end
    }

    /// Returns `true` if at least one instant is in both ranges.
    /// Ranges that only touch at one instant intersect.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    /// use dtt::range::DateTimeRange;
    ///
    /// let t = |s: &str| DateTime::parse(s);
    /// let a = DateTimeRange::new(t("2024-01-01T00:00:00Z")?, t("2024-01-02T00:00:00Z")?)?;
    /// let b = DateTimeRange::new(t("2024-01-02T00:00:00Z")?, t("2024-01-03T00:00:00Z")?)?;
    /// assert!(a.intersects(&b));
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    #[must_use]
    pub fn intersects(&self, other: &Self) -> bool {
        self.start <= other.end && other.start <= self.end
    }

    /// Returns the instants common to both ranges, or `None` if they
    /// are disjoint. Touching ranges give a single-instant range.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    /// use dtt::range::DateTimeRange;
    ///
    /// let t = |s: &str| DateTime::parse(s);
    /// let a = DateTimeRange::new(t("2024-01-01T00:00:00Z")?, t("2024-01-03T00:00:00Z")?)?;
    /// let b = DateTimeRange::new(t("2024-01-02T00:00:00Z")?, t("2024-01-04T00:00:00Z")?)?;
    /// let both = a.intersection(&b);
    /// assert_eq!(both, Some(DateTimeRange::new(t("2024-01-02T00:00:00Z")?, t("2024-01-03T00:00:00Z")?)?));
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    #[must_use]
    pub fn intersection(&self, other: &Self) -> Option<Self> {
        self.intersects(other).then(|| Self {
            start: self.start.max(other.start),
            end: self.end.min(other.end),
        })
    }

    /// Returns the smallest range covering both, if they overlap or
    /// touch; `None` if there is a gap between them.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    /// use dtt::range::DateTimeRange;
    ///
    /// let t = |s: &str| DateTime::parse(s);
    /// let a = DateTimeRange::new(t("2024-01-01T00:00:00Z")?, t("2024-01-02T00:00:00Z")?)?;
    /// let b = DateTimeRange::new(t("2024-01-02T00:00:00Z")?, t("2024-01-03T00:00:00Z")?)?;
    /// let c = DateTimeRange::new(t("2024-01-05T00:00:00Z")?, t("2024-01-06T00:00:00Z")?)?;
    /// assert!(a.union(&b).is_some());
    /// assert_eq!(a.union(&c), None);
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    #[must_use]
    pub fn union(&self, other: &Self) -> Option<Self> {
        self.intersects(other).then(|| Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        })
    }

    /// Returns `end - start`.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    /// use dtt::range::DateTimeRange;
    ///
    /// let r = DateTimeRange::new(
    ///     DateTime::parse("2024-01-01T00:00:00Z")?,
    ///     DateTime::parse("2024-01-01T06:30:00Z")?,
    /// )?;
    /// assert_eq!(r.duration(), time::Duration::minutes(390));
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    #[must_use]
    pub fn duration(&self) -> Duration {
        self.end.duration_since(&self.start)
    }
}
