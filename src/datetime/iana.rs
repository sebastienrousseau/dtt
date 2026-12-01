// Copyright © 2025 DateTime (DTT) library.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! IANA timezone names with DST, behind the `iana-tz` feature.
//!
//! Zone data comes from `tzdb_data`, which embeds the IANA tz database
//! as static `tz-rs` values: nothing is read from the filesystem and
//! nothing is allocated per lookup. The DST policy is described in
//! `docs/iana-dst-policy.md`.

use super::DateTime;
use crate::error::DateTimeError;
use std::time::SystemTime;
use time::{OffsetDateTime, PrimitiveDateTime, UtcOffset};

/// The offset `zone` applies at `unix_time` (seconds since the epoch),
/// or `None` for an unknown zone.
fn offset_at(zone: &str, unix_time: i64) -> Option<UtcOffset> {
    let tz = tzdb_data::find_tz(zone.as_bytes())?;
    let local = tz.find_local_time_type(unix_time).ok()?;
    UtcOffset::from_whole_seconds(local.ut_offset()).ok()
}

/// Re-expresses the instant `utc` in `zone`.
fn in_zone(
    utc: OffsetDateTime,
    zone: &str,
) -> Result<DateTime, DateTimeError> {
    let offset = offset_at(zone, utc.unix_timestamp())
        .ok_or(DateTimeError::InvalidTimezone)?;
    let local = utc.to_offset(offset);
    Ok(DateTime {
        datetime: PrimitiveDateTime::new(local.date(), local.time()),
        offset,
    })
}

#[cfg_attr(docsrs, doc(cfg(feature = "iana-tz")))]
impl DateTime {
    /// Creates a `DateTime` for the current instant in the IANA zone
    /// `iana` (for example `"Europe/London"`), with the offset in force
    /// now, DST included.
    ///
    /// Names are matched case-insensitively, as `tzdb_data` does. The
    /// short codes of [`DateTime::new_with_tz`] (`EST_USA`, ...) are not
    /// IANA names and are rejected here.
    ///
    /// # Errors
    ///
    /// Returns [`DateTimeError::InvalidTimezone`] if `iana` is not a
    /// zone in the embedded database.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    ///
    /// let kolkata = DateTime::new_with_tz_iana("Asia/Kolkata")?;
    /// assert_eq!(kolkata.offset().whole_minutes(), 330);
    /// assert!(DateTime::new_with_tz_iana("Foo/Bar").is_err());
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    pub fn new_with_tz_iana(iana: &str) -> Result<Self, DateTimeError> {
        in_zone(OffsetDateTime::from(SystemTime::now()), iana)
    }

    /// Converts this instant to the IANA zone `iana`, using the offset
    /// that zone applies at this instant.
    ///
    /// # DST disambiguation
    ///
    /// The conversion starts from an absolute instant, so it is never
    /// ambiguous: every instant has exactly one offset in a zone. When
    /// clocks fall back (Europe/London, 2024-10-27, 02:00 BST becomes
    /// 01:00 GMT at 01:00 UTC), the local times 01:00 to 01:59 occur
    /// twice; `00:30Z` maps to `01:30+01:00` and `01:30Z` to
    /// `01:30+00:00`. At the transition instant itself the
    /// post-transition offset applies. When clocks spring forward, the
    /// skipped local times are never produced. See
    /// `docs/iana-dst-policy.md`.
    ///
    /// # Errors
    ///
    /// Returns [`DateTimeError::InvalidTimezone`] if `iana` is not a
    /// zone in the embedded database.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    ///
    /// let utc = DateTime::parse("2024-10-27T01:30:00Z")?;
    /// let london = utc.convert_to_iana("Europe/London")?;
    /// assert_eq!(london.format_rfc3339()?, "2024-10-27T01:30:00Z");
    ///
    /// let summer = DateTime::parse("2024-07-01T12:00:00Z")?
    ///     .convert_to_iana("Europe/London")?;
    /// assert_eq!(summer.format_rfc3339()?, "2024-07-01T13:00:00+01:00");
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    pub fn convert_to_iana(
        &self,
        iana: &str,
    ) -> Result<Self, DateTimeError> {
        in_zone(self.datetime.assume_offset(self.offset), iana)
    }
}
