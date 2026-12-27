use laravel::inertia;
use laravel::prelude::*;

use crate::domain::content_status::{Action, transition};
use crate::http::handlers::{beside_field, contents};
use crate::models::{Content, Mode};

#[laravel::input]
#[validate(authenticated)]
pub struct Selection {
    #[validate(required)]
    mode: Mode,
}

pub async fn store(content: Content, Valid(form): Valid<Selection>) -> laravel::Result<Redirect> {
    transition(content.id, Action::Select { mode: form.mode })
        .await
        .map_err(|error| beside_field("mode", error))?;
    inertia::flash("notice", "Ide dipilih.")?;

    Ok(redirect!(contents::show, &content))
}
