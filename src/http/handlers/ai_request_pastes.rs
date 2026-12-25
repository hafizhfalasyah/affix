use laravel::prelude::*;

use crate::domain::ai_requests;
use crate::http::handlers::beside_field;
use crate::models::AiRequest;

#[laravel::input]
#[validate(authenticated)]
pub struct PastedAnswer {
    #[validate(required, max_length(50_000), label = "AI answer")]
    answer: String,
}

pub async fn store(ai_request: AiRequest, Valid(form): Valid<PastedAnswer>) -> laravel::Result<Redirect> {
    ai_requests::paste(&ai_request, &form.answer)
        .await
        .map_err(|error| beside_field("answer", error))?;

    Ok(Redirect::back())
}
