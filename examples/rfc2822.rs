#![allow(missing_docs)]

// RFC 2822 dates from email headers and HTTP `Date:` headers.

use dtt::prelude::*;

fn main() -> Result<(), AppError> {
    for header in [
        "Mon, 15 Jan 2024 10:30:00 +0000",
        "15 Jan 2024 10:30:00 +0000",
        "Mon, 15 Jan 24 05:30:00 EST",
        "Mon, 15 Jan 2024 10:30:00 GMT",
    ] {
        let dt = DateTime::parse_rfc2822(header)?;
        println!("{header:34} -> {}", dt.format_rfc3339()?);
    }

    // Bare `EST` is fine here (RFC 2822 fixes it at -05:00) but is
    // rejected by `convert_to_tz`, where it would be ambiguous.
    assert!(DateTime::default().convert_to_tz("EST").is_err());
    assert!(DateTime::parse_rfc2822("not a date").is_err());
    Ok(())
}
