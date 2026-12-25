use laravel::prelude::*;

use crate::domain::ai_requests;
use crate::http::handlers::beside_field;
use crate::models::AiPurpose;

const PROMPT: &str = "Balas dengan satu kata: siap";

pub async fn store() -> laravel::Result<Redirect> {
    ai_requests::start(AiPurpose::Test, None, None, PROMPT)
        .await
        .map_err(|error| beside_field("ai_test", error))?;

    Ok(Redirect::back())
}
