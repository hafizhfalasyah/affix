use laravel::inertia;
use laravel::prelude::*;

use crate::domain::content_status::{Action, transition};
use crate::http::handlers::{beside_field, contents, wib_time};
use crate::models::Content;

#[laravel::input]
#[validate(authenticated)]
pub struct Schedule {
    #[validate(required, date_format("%Y-%m-%dT%H:%M"), label = "publish time")]
    planned_at: String,
}

pub async fn store(content: Content, Valid(form): Valid<Schedule>) -> laravel::Result<Redirect> {
    let planned_at = wib_time("planned_at", &form.planned_at)?;

    transition(content.id, Action::Schedule { planned_at })
        .await
        .map_err(|error| beside_field("planned_at", error))?;
    inertia::flash(
        "notice",
        "Rencana tayang disimpan. Jadwalkan videonya di TikTok Studio.",
    )?;

    Ok(redirect!(contents::show, &content))
}
