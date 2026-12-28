use laravel::inertia::{self, Page, props};

use crate::domain::ai_requests::{self, AiRequestView};
use crate::models::{AiPurpose, AiRequest};
use crate::services::telegram;

pub async fn index() -> laravel::Result<Page> {
    let newest = AiRequest::query()
        .filter(AiRequest::purpose.eq(AiPurpose::Test))
        .order_by(AiRequest::id.desc())
        .first()
        .await?;

    Ok(inertia::render(
        "Settings/Index",
        props! {
            ai_ready => ai_requests::models().is_some(),
            sent_today => ai_requests::sent_today().await?,
            telegram => telegram::connection().await?,
            ai_request => newest.as_ref().map(AiRequestView::from),
        },
    ))
}
