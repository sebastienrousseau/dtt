#![allow(missing_docs)]

// ISO 8601 week dates (`2024-W03-1`) and ordinal dates (`2024-015`).

use dtt::prelude::*;

fn main() -> Result<(), AppError> {
    let from_week = DateTime::parse("2024-W03-1")?;
    let from_ordinal = DateTime::parse("2024-015")?;
    println!("2024-W03-1 -> {from_week}");
    println!("2024-015   -> {from_ordinal}");
    assert_eq!(from_week, from_ordinal);

    // Near 1 January the ISO week-numbering year can differ from the
    // calendar year.
    let new_year = DateTime::parse("2022-01-01")?;
    println!(
        "2022-01-01 is {} (ISO year {}), ordinal {}",
        new_year.format_iso_week_date()?,
        new_year.iso_year(),
        new_year.format_iso_ordinal_date()?,
    );

    // Week 54 does not exist.
    assert!(DateTime::parse("2024-W54-1").is_err());
    Ok(())
}
