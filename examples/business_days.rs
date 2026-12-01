#![allow(missing_docs)]

// Business-day arithmetic with a custom holiday calendar.

use dtt::business::HolidayCalendar;
use dtt::prelude::*;
use time::Month;

/// A toy calendar: 1 January and 25 December.
struct Holidays;

impl HolidayCalendar for Holidays {
    fn is_holiday(&self, dt: &DateTime) -> bool {
        matches!(
            (dt.month(), dt.day()),
            (Month::January, 1) | (Month::December, 25)
        )
    }
}

fn main() -> Result<(), AppError> {
    let trade = DateTime::parse("2024-12-23T16:00:00Z")?; // Monday
    let t_plus_2 = trade.add_business_days(2)?;
    let t_plus_2_cal = trade.add_business_days_in(2, &Holidays)?;
    println!("trade        : {trade}");
    println!("T+2          : {t_plus_2}");
    println!("T+2 holidays : {t_plus_2_cal}");

    let friday = DateTime::parse("2024-12-27T09:00:00Z")?;
    println!("after Friday : {}", friday.next_business_day()?);
    println!(
        "before Mon   : {}",
        DateTime::parse("2024-12-30T09:00:00Z")?
            .previous_business_day()?
    );
    Ok(())
}
