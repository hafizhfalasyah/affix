use laravel::inertia;
use laravel::prelude::*;

use crate::domain::content_status::{Action, transition};
use crate::http::handlers::{beside_field, contents};
use crate::models::{Content, Mode};

#[laravel::input]
#[validate(authenticated)]
pub struct ModeChange {
    #[validate(required)]
    mode: Mode,
}

pub async fn update(content: Content, Valid(form): Valid<ModeChange>) -> laravel::Result<Redirect> {
    transition(content.id, Action::ChangeMode { mode: form.mode })
        .await
        .map_err(|error| beside_field("mode", error))?;
    inertia::flash("notice", "Mode diganti.")?;

    Ok(redirect!(contents::show, &content))
}
