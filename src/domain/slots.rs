//! When to publish the next video. The days and the hour are an initial guess, not the owner's data.

use laravel::time::civil::Weekday;
use laravel::time::{Dates, Timestamp, ToSpan};

const DAYS: [Weekday; 3] = [Weekday::Tuesday, Weekday::Thursday, Weekday::Saturday];
const HOUR: i8 = 19;

/// The first slot after `now` that is not in `taken`.
pub fn next_free(now: Timestamp, taken: &[Timestamp]) -> laravel::Result<Timestamp> {
    let mut day = now.in_tz("Asia/Jakarta")?.date();

    loop {
        if DAYS.contains(&day.weekday()) {
            let slot = day.at(HOUR, 0, 0, 0).in_tz("Asia/Jakarta")?.timestamp();

            if slot > now && !taken.contains(&slot) {
                return Ok(slot);
            }
        }

        day = day.plus(1.day());
    }
}
