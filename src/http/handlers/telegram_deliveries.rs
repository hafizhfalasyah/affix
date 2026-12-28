use laravel::prelude::*;

use crate::domain::brief::{BriefError, material_warning, sections};
use crate::http::handlers::beside_field;
use crate::models::{Brief, Content, Product};
use crate::services::telegram::{self, delivery};

pub async fn store(brief: Brief) -> laravel::Result<Redirect> {
    if !brief.is_active {
        return Err(beside_field("telegram", BriefError::Changed.into()));
    }

    let content = Content::find_or_fail(brief.content_id).await?;
    let product = Product::find_or_fail(content.product_id).await?;
    let sections = sections(&serde_json::from_value(brief.payload)?, material_warning(&product));

    delivery::start(brief.id, telegram::messages(&sections))
        .await
        .map_err(|error| beside_field("telegram", error))?;

    Ok(Redirect::back())
}
