use laravel::inertia;
use laravel::prelude::*;

use crate::domain::content_status::{Action, transition};
use crate::http::handlers::{beside_field, contents};
use crate::models::Content;

#[laravel::input]
#[validate(authenticated)]
pub struct ScheduleCancellation {
    #[validate(required, max_length(1000))]
    reason: String,
}

pub async fn store(content: Content, Valid(form): Valid<ScheduleCancellation>) -> laravel::Result<Redirect> {
    transition(content.id, Action::CancelSchedule { reason: form.reason })
        .await
        .map_err(|error| beside_field("reason", error))?;
    inertia::flash("notice", "Jadwal dibatalkan.")?;

    Ok(redirect!(contents::show, &content))
}
