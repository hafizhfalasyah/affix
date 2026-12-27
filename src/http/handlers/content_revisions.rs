use laravel::inertia;
use laravel::prelude::*;

use crate::domain::content_status::{Action, transition};
use crate::http::handlers::{beside_field, contents};
use crate::models::Content;

#[laravel::input]
#[validate(authenticated)]
pub struct Revision {
    #[validate(required, max_length(1000), label = "revision note")]
    note: String,
}

pub async fn store(content: Content, Valid(form): Valid<Revision>) -> laravel::Result<Redirect> {
    transition(content.id, Action::Revise { note: form.note })
        .await
        .map_err(|error| beside_field("note", error))?;
    inertia::flash("notice", "Konten kembali ke Produksi.")?;

    Ok(redirect!(contents::show, &content))
}
