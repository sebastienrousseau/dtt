// Copyright © 2025 DateTime (DTT) library.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Allocation-free RFC 3339 formatting.
//!
//! Produces exactly the bytes `time`'s `Rfc3339` formatter produces,
//! into a stack buffer, then hands them to the caller's writer in one
//! `write_str` call.

use super::DateTime;
use crate::error::DateTimeError;
use std::fmt;

/// Longest RFC 3339 string: `YYYY-MM-DDTHH:MM:SS.nnnnnnnnn+HH:MM`.
const MAX_LEN: usize = 35;

/// A fixed-capacity ASCII buffer on the stack.
struct Buf {
    bytes: [u8; MAX_LEN],
    len: usize,
}

impl Buf {
    fn push(&mut self, byte: u8) {
        if let Some(slot) = self.bytes.get_mut(self.len) {
            *slot = byte;
            self.len += 1;
        }
    }

    /// Appends two zero-padded decimal digits of `value` (< 100).
    fn two(&mut self, value: u8) {
        self.push(b'0' + value / 10);
        self.push(b'0' + value % 10);
    }

    fn as_str(&self) -> Result<&str, DateTimeError> {
        self.bytes
            .get(..self.len)
            .and_then(|b| std::str::from_utf8(b).ok())
            .ok_or(DateTimeError::InvalidFormat)
    }
}

/// Lowest decimal digit of `value` as an ASCII byte.
fn ascii_digit(value: u32) -> u8 {
    // `value % 10` is below 10, so the conversion always succeeds.
    b'0' + u8::try_from(value % 10).unwrap_or(0)
}

/// Writes the trimmed fractional second, as `time` does: no
/// fraction when zero, otherwise the fewest digits that keep the
/// value exact.
fn fraction(buf: &mut Buf, nanos: u32) {
    if nanos == 0 {
        return;
    }
    let mut digits = [0_u8; 9];
    let mut value = nanos;
    for slot in digits.iter_mut().rev() {
        *slot = ascii_digit(value);
        value /= 10;
    }
    let trimmed = digits.iter().rposition(|d| *d != b'0').unwrap_or(0);
    buf.push(b'.');
    for d in digits.iter().take(trimmed + 1) {
        buf.push(*d);
    }
}

/// Fills `YYYY-MM-DDTHH:MM:SS`, the fixed-width head of the string.
fn head(year: u32, month: u8, day: u8, hms: (u8, u8, u8)) -> Buf {
    let (hour, minute, second) = hms;
    let mut bytes = [0_u8; MAX_LEN];
    bytes[..19].copy_from_slice(&[
        ascii_digit(year / 1000),
        ascii_digit(year / 100),
        ascii_digit(year / 10),
        ascii_digit(year),
        b'-',
        b'0' + month / 10,
        b'0' + month % 10,
        b'-',
        b'0' + day / 10,
        b'0' + day % 10,
        b'T',
        b'0' + hour / 10,
        b'0' + hour % 10,
        b':',
        b'0' + minute / 10,
        b'0' + minute % 10,
        b':',
        b'0' + second / 10,
        b'0' + second % 10,
    ]);
    Buf { bytes, len: 19 }
}

/// Encodes `value` as RFC 3339 into a stack buffer.
fn encode(value: &DateTime) -> Result<Buf, DateTimeError> {
    let (off_h, off_m, off_s) = value.offset.as_hms();
    let (year, month, day) = value.datetime.date().to_calendar_date();
    let year = u32::try_from(year)
        .ok()
        .filter(|y| *y <= 9999)
        .ok_or(DateTimeError::InvalidFormat)?;
    if off_h.unsigned_abs() > 23 || off_s != 0 {
        return Err(DateTimeError::InvalidFormat);
    }
    let (hour, minute, second, nanos) =
        value.datetime.time().as_hms_nano();
    let mut buf =
        head(year, u8::from(month), day, (hour, minute, second));
    fraction(&mut buf, nanos);
    if value.offset.is_utc() {
        buf.push(b'Z');
    } else {
        buf.push(if value.offset.is_negative() {
            b'-'
        } else {
            b'+'
        });
        buf.two(off_h.unsigned_abs());
        buf.push(b':');
        buf.two(off_m.unsigned_abs());
    }
    Ok(buf)
}

impl DateTime {
    /// Appends the RFC 3339 form of this `DateTime` to `out` without
    /// allocating.
    ///
    /// The output is byte-identical to [`DateTime::format_rfc3339`],
    /// which returns a new `String` per call. This method formats into
    /// a stack buffer and appends it to any [`fmt::Write`] in a single
    /// `write_str`, so a reused `String` with spare capacity, or a
    /// fixed-size writer, never touches the heap.
    ///
    /// # Errors
    ///
    /// Returns [`DateTimeError::InvalidFormat`] when the value has no
    /// RFC 3339 form (a year outside `0..=9999`, an offset with a
    /// seconds component or with more than 23 hours), or when `out`
    /// reports an error. Nothing is written in the first case.
    ///
    /// # Examples
    ///
    /// ```
    /// use dtt::datetime::DateTime;
    ///
    /// let dt = DateTime::parse("2024-01-15T10:30:00.25+05:30")?;
    /// let mut line = String::with_capacity(64);
    /// line.push_str("ts=");
    /// dt.format_rfc3339_into(&mut line)?;
    /// assert_eq!(line, "ts=2024-01-15T10:30:00.25+05:30");
    /// # Ok::<(), dtt::error::DateTimeError>(())
    /// ```
    pub fn format_rfc3339_into<W: fmt::Write + ?Sized>(
        &self,
        out: &mut W,
    ) -> Result<(), DateTimeError> {
        let buf = encode(self)?;
        out.write_str(buf.as_str()?)
            .map_err(|_| DateTimeError::InvalidFormat)
    }
}
