use laravel::inertia;
use laravel::prelude::*;

use crate::domain::content_status::{Action, TransitionError, transition};
use crate::http::handlers::{beside_field, contents, wib_time};
use crate::models::Content;

#[laravel::input]
#[validate(authenticated)]
pub struct Publication {
    #[validate(required, max_length(2048), label = "video link")]
    tiktok_url: String,
    #[validate(required, date_format("%Y-%m-%dT%H:%M"), label = "publish time")]
    published_at: String,
}

pub async fn store(content: Content, Valid(form): Valid<Publication>) -> laravel::Result<Redirect> {
    let publish = Action::Publish {
        tiktok_url: form.tiktok_url,
        published_at: wib_time("published_at", &form.published_at)?,
    };

    transition(content.id, publish)
        .await
        .map_err(|error| match error.downcast_ref() {
            Some(TransitionError::PublishedAtInFuture | TransitionError::PublishedAtBeforeContent) => {
                beside_field("published_at", error)
            }
            _ => beside_field("tiktok_url", error),
        })?;
    inertia::flash("notice", "Video tercatat tayang.")?;

    Ok(redirect!(contents::show, &content))
}
