#![allow(missing_docs)]

// Datetime ranges: containment, overlap, intersection and union.

use dtt::prelude::*;
use dtt::range::DateTimeRange;

fn main() -> Result<(), AppError> {
    let t = DateTime::parse;
    let meeting = DateTimeRange::new(
        t("2024-01-15T09:00:00Z")?,
        t("2024-01-15T10:30:00Z")?,
    )?;
    let focus = DateTimeRange::new(
        t("2024-01-15T10:00:00Z")?,
        t("2024-01-15T12:00:00Z")?,
    )?;

    println!("meeting lasts {}", meeting.duration());
    println!("overlap: {}", meeting.intersects(&focus));
    if let Some(clash) = meeting.intersection(&focus) {
        println!("clash: {} .. {}", clash.start(), clash.end());
    }
    if let Some(block) = meeting.union(&focus) {
        println!("busy:  {} .. {}", block.start(), block.end());
    }
    println!(
        "10:15 is in the meeting: {}",
        meeting.contains(&t("2024-01-15T10:15:00Z")?)
    );

    // Reversed bounds are rejected.
    assert_eq!(
        DateTimeRange::new(meeting.end(), meeting.start()),
        Err(DateTimeError::InvalidRange)
    );
    Ok(())
}
