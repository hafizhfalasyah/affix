use laravel::inertia;
use laravel::prelude::*;

use crate::domain::content_status::save_checks;
use crate::http::handlers::{beside_field, contents};
use crate::models::Content;

/// Every ticked check. A form without a tick sends none.
#[laravel::input]
#[validate(authenticated)]
pub struct TickedChecks {
    #[serde(default)]
    #[validate(max_items(20))]
    checks: Vec<String>,
}

pub async fn update(content: Content, Valid(form): Valid<TickedChecks>) -> laravel::Result<Redirect> {
    save_checks(content.id, &form.checks)
        .await
        .map_err(|error| beside_field("checks", error))?;
    inertia::flash("notice", "Checklist disimpan.")?;

    Ok(redirect!(contents::show, &content))
}
