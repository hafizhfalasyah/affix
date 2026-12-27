use laravel::inertia;
use laravel::prelude::*;

use crate::domain::content_status::{Action, transition};
use crate::http::handlers::{beside_field, contents, ideas};
use crate::models::Content;

#[laravel::input]
#[validate(authenticated)]
pub struct Rejection {
    #[validate(required, max_length(1000))]
    reason: String,
}

pub async fn store(content: Content, Valid(form): Valid<Rejection>) -> laravel::Result<Redirect> {
    transition(content.id, Action::Reject { reason: form.reason })
        .await
        .map_err(|error| beside_field("reason", error))?;
    inertia::flash("notice", "Ide ditolak.")?;

    Ok(redirect!(ideas::index))
}

pub async fn destroy(content: Content) -> laravel::Result<Redirect> {
    transition(content.id, Action::Reopen)
        .await
        .map_err(|error| beside_field("content", error))?;
    inertia::flash("notice", "Ide dikembalikan.")?;

    Ok(redirect!(contents::show, &content))
}
