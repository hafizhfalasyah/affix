use laravel::prelude::*;

use crate::ai::agents::brief_agent;
use crate::domain::ai_requests;
use crate::http::handlers::beside_field;
use crate::models::{AiPurpose, Content, Product};

pub async fn store(content: Content) -> laravel::Result<Redirect> {
    let product = Product::find_or_fail(content.product_id).await?;
    let prompt = brief_agent::prompt_for(&content, &product).await?;

    ai_requests::start(AiPurpose::Brief, Some(product.id), Some(content.id), &prompt)
        .await
        .map_err(|error| beside_field("brief_request", error))?;

    Ok(Redirect::back())
}
