#![allow(missing_docs)]

// IANA timezones with DST (requires `--features iana-tz`).

use dtt::prelude::*;

fn main() -> Result<(), AppError> {
    // British Summer Time: +00:00 in winter, +01:00 in summer.
    for utc in ["2024-01-15T12:00:00Z", "2024-07-15T12:00:00Z"] {
        let london =
            DateTime::parse(utc)?.convert_to_iana("Europe/London")?;
        println!("London  {utc} -> {london}");
    }

    // US Eastern: EST (-05:00) and EDT (-04:00).
    for utc in ["2024-01-15T12:00:00Z", "2024-07-15T12:00:00Z"] {
        let ny = DateTime::parse(utc)?
            .convert_to_iana("America/New_York")?;
        println!("NewYork {utc} -> {ny}");
    }

    // India has no DST: always +05:30.
    let kolkata = DateTime::new_with_tz_iana("Asia/Kolkata")?;
    println!("Kolkata now -> {kolkata}");

    // Unknown names are an error, not a guess.
    assert!(DateTime::new_with_tz_iana("Foo/Bar").is_err());
    Ok(())
}
