use laravel::inertia::{self, Page, props};

use crate::domain::ai_requests::{self, AiRequestView};
use crate::models::AiRequest;

pub async fn index() -> laravel::Result<Page> {
    let newest = AiRequest::query().order_by(AiRequest::id.desc()).first().await?;

    Ok(inertia::render(
        "Settings/Index",
        props! {
            ai_ready => ai_requests::models().is_some(),
            sent_today => ai_requests::sent_today().await?,
            ai_request => newest.as_ref().map(AiRequestView::from),
        },
    ))
}
