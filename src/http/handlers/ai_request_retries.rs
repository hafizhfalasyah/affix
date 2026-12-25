use laravel::prelude::*;

use crate::domain::ai_requests;
use crate::http::handlers::beside_field;
use crate::models::AiRequest;

pub async fn store(ai_request: AiRequest) -> laravel::Result<Redirect> {
    ai_requests::retry(&ai_request)
        .await
        .map_err(|error| beside_field("ai_request", error))?;

    Ok(Redirect::back())
}
