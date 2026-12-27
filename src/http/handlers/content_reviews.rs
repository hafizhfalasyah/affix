use laravel::inertia;
use laravel::prelude::*;

use crate::domain::content_status::{Action, transition};
use crate::http::handlers::{beside_field, contents};
use crate::models::Content;

pub async fn store(content: Content) -> laravel::Result<Redirect> {
    transition(content.id, Action::SubmitForReview)
        .await
        .map_err(|error| beside_field("status", error))?;
    inertia::flash("notice", "Video siap diperiksa.")?;

    Ok(redirect!(contents::show, &content))
}
