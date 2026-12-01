// Copyright © 2025 DateTime (DTT) library.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! RFC 2822 (email and HTTP `Date:` header) parsing.

use super::DateTime;
use crate::error::DateTimeError;
use time::format_description::well_known::Rfc2822;
use time::{OffsetDateTime, PrimitiveDateTime};

impl DateTime {
    /// Parses an RFC 2822 date-time, as used in email headers and the
    /// HTTP `Date:` header (`IMF-fixdate` is an RFC 2822 subset).
    ///
    /// Parsing is delegated to `time`'s `Rfc2822` description, so the
    /// accepted input is exactly what that parser accepts:
    ///
    /// - The leading weekday (`Mon, `) is optional; when present it
    ///   must match the date.
    /// - Two-digit years follow the RFC's obsolete-year rule: `00`-`49`
    ///   become `2000`-`2049`, `50`-`99` become `1950`-`1999`. Four-digit
    ///   years must be 1900 or later.
    /// - The offset is kept as written.
    ///
    /// # Zone names
    ///
    /// RFC 2822 section 4.3 defines a fixed set of obsolete zone names,
    /// which this parser accepts: `UT` and `GMT` (`+00:00`) and the US
    /// zones `EST` `-05:00`, `EDT` `-04:00`, `CST` `-06:00`, `CDT`
    /// `-05:00`, `MST` `-07:00`, `MDT` `-06:00`, `PST` `-08:00`, `PDT`
    /// `-07:00`. Single-letter military zones read as `+00:00`, as the
    /// RFC advises.
    ///
    /// This is deliberately different from [`DateTime::convert_to_tz`],
    /// which rejects bare `EST` and `CST`: there the code could mean
    /// several real-world zones (`CST` is also China Standard Time),
    /// while inside an RFC 2822 date the RFC fixes its meaning.
    ///
    /// # Errors
    ///
    /// Returns [`DateTimeError::InvalidFormat`] for any input `time`'s
    /// RFC 2822 parser rejects.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    ///
    /// let dt = DateTime::parse_rfc2822("Mon, 15 Jan 2024 10:30:00 +0000")?;
    /// assert_eq!(dt.format_rfc3339()?, "2024-01-15T10:30:00Z");
    ///
    /// let est = DateTime::parse_rfc2822("15 Jan 24 05:30:00 EST")?;
    /// assert_eq!(est, dt); // same instant
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    pub fn parse_rfc2822(input: &str) -> Result<Self, DateTimeError> {
        let odt = OffsetDateTime::parse(input, &Rfc2822)
            .map_err(|_| DateTimeError::InvalidFormat)?;
        Ok(Self {
            datetime: PrimitiveDateTime::new(odt.date(), odt.time()),
            offset: odt.offset(),
        })
    }
}
