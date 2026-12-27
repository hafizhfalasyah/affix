use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{Content, ContentStatus};

#[laravel::query]
pub struct Week {
    week: Option<Date>,
}

#[derive(Serialize)]
struct Day {
    date: Date,
    contents: Vec<Entry>,
}

#[derive(Serialize)]
struct Entry {
    id: u64,
    title: String,
    product_name: String,
    status_label: &'static str,
    /// When the video goes live, or when it did.
    at: Timestamp,
}

/// The first moments of seven days, Monday to Sunday, and of the Monday after them.
type Bounds = [(Date, Timestamp); 8];

/// Scheduled and published videos of one week in WIB. Any day of the week opens it.
pub async fn index(Query(filter): Query<Week>) -> laravel::Result<Page> {
    let today = laravel::now().in_tz("Asia/Jakarta")?.date();
    let this_week = bounds(today).or_abort(500)?;
    // A date at the edge of the calendar has no whole week around it...
    let week = filter.week.and_then(bounds).unwrap_or(this_week);
    let (from, until) = (week[0].1, week[7].1);
    let contents = Content::query()
        .filter(db::any([
            db::all([
                Content::status.eq(ContentStatus::Scheduled),
                Content::planned_at.ge(from),
                Content::planned_at.lt(until),
            ]),
            db::all([
                Content::status.is_in([ContentStatus::Published, ContentStatus::Evaluated]),
                Content::published_at.ge(from),
                Content::published_at.lt(until),
            ]),
        ]))
        .with(Content::product)
        .get()
        .await?;
    let mut entries: Vec<_> = contents
        .into_iter()
        .filter_map(|content| {
            let at = if content.status == ContentStatus::Scheduled {
                content.planned_at
            } else {
                content.published_at
            };

            Some(Entry {
                id: content.id,
                product_name: content.product.name.clone(),
                title: content.title,
                status_label: content.status.label(),
                at: at?,
            })
        })
        .collect();
    entries.sort_by_key(|entry| (entry.at, entry.id));

    let mut days = Vec::with_capacity(7);

    for bounds in week.windows(2) {
        let later = entries.partition_point(|entry| entry.at < bounds[1].1);

        days.push(Day {
            date: bounds[0].0,
            contents: entries.drain(..later).collect(),
        });
    }

    Ok(inertia::render(
        "Calendar/Index",
        props! {
            days,
            today,
            is_current_week => week == this_week,
            previous_week => week[0].0.minus(1.day()),
            next_week => week[7].0,
        },
    ))
}

fn bounds(day: Date) -> Option<Bounds> {
    let monday = day
        .checked_sub(i64::from(day.weekday().to_monday_zero_offset()).days())
        .ok()?;
    let mut bounds = [(monday, Timestamp::UNIX_EPOCH); 8];

    for (offset, bound) in (0_i64..).zip(&mut bounds) {
        let date = monday.checked_add(offset.days()).ok()?;

        *bound = (date, date.in_tz("Asia/Jakarta").ok()?.timestamp());
    }

    Some(bounds)
}
