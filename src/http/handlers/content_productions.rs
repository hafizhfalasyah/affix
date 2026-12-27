use laravel::inertia;
use laravel::prelude::*;

use crate::domain::content_status::{Action, transition};
use crate::http::handlers::{beside_field, contents};
use crate::models::Content;

pub async fn store(content: Content) -> laravel::Result<Redirect> {
    // AI production needs an estimate, which nothing gives before AI mode exists...
    let start = Action::StartProduction {
        estimated_cost_idr: None,
    };

    transition(content.id, start)
        .await
        .map_err(|error| beside_field("status", error))?;
    inertia::flash("notice", "Produksi dimulai.")?;

    Ok(redirect!(contents::show, &content))
}
