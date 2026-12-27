//! Requests to the text AI. Each one is recorded first, sent by a job, and answered once.

use laravel::ai::{Agent, Schema};
use laravel::config::ai::{Ai, ProviderConfig};
use laravel::db::{self, Builder, Condition};
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::time::Timestamp;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::ai::agents::brief_agent::{self, BriefAgent};
use crate::ai::agents::idea_agent::{IdeaAgent, IdeaOutput};
use crate::domain::brief::{self, BriefError, BriefPayload, Problem};
use crate::domain::ideas;
use crate::jobs::RunAiRequest;
use crate::models::{AiFailure, AiPurpose, AiRequest, AiRequestStatus, Brief, BriefSource, Content, Product};

/// Why a request or a pasted answer was refused, in words the owner can act on.
#[derive(Clone, Debug, PartialEq, thiserror::Error, Status)]
pub enum AiRequestError {
    #[error("Permintaan yang sama masih berjalan. Tunggu sampai selesai.")]
    #[status(409)]
    AlreadyRunning,

    #[error("Permintaan ini sudah punya jawaban.")]
    #[status(409)]
    AlreadyAnswered,

    #[error("Permintaan ini tidak bisa diulang.")]
    #[status(409)]
    CannotRetry,

    #[error("Permintaan ini tidak menerima jawaban tempel.")]
    #[status(409)]
    NothingToPaste,

    #[error("Teks ini bukan JSON yang utuh. Salin seluruh jawaban AI, dari {{ sampai }}.")]
    #[status(422)]
    NotJson,

    #[error("Isi JSON tidak sesuai format yang diminta. Minta AI mengulang sesuai skema, lalu tempel lagi.")]
    #[status(422)]
    WrongShape,
}

/// What the owner sees of a request. The stored answer and token counts stay on the server.
#[derive(Serialize)]
pub struct AiRequestView {
    id: u64,
    purpose_label: &'static str,
    status: AiRequestStatus,
    status_label: &'static str,
    message: Option<&'static str>,
    created_at: Timestamp,
    can_retry: bool,
    copy_text: Option<String>,
}

impl From<&AiRequest> for AiRequestView {
    fn from(request: &AiRequest) -> Self {
        Self {
            id: request.id,
            purpose_label: request.purpose.label(),
            status: request.status,
            status_label: request.status.label(),
            message: request.error.map(AiFailure::message),
            created_at: request.created_at,
            can_retry: can_retry(request),
            copy_text: copy_text(request),
        }
    }
}

/// The models to try in order, or `None` while no Gemini key is configured.
pub fn models() -> Option<[String; 2]> {
    let config = laravel::config();
    let ai = config.section::<Ai>();

    match ai.provider(&ai.default)? {
        ProviderConfig::Gemini(gemini) if gemini.api_key.is_some() => {
            Some([gemini.default_model.clone(), gemini.cheapest_model.clone()])
        }
        _ => None,
    }
}

/// Requests that reached the provider since midnight in WIB.
pub async fn sent_today() -> laravel::Result<u64> {
    let midnight = laravel::now().in_tz("Asia/Jakarta")?.start_of_day()?.timestamp();

    AiRequest::query()
        .filter(AiRequest::model.is_not_null())
        .filter(AiRequest::created_at.ge(midnight))
        .count()
        .await
}

/// Record a request and queue it. Without a key it is stored as failed, so its prompt can be copied.
pub async fn start(
    purpose: AiPurpose,
    product_id: Option<u64>,
    content_id: Option<u64>,
    prompt: &str,
) -> laravel::Result<AiRequest> {
    let has_key = models().is_some();

    let request = db::transaction(async |tx| {
        lock_product(product_id).await?;

        if purpose == AiPurpose::Brief && !brief::is_open(&find_content(content_id).await?) {
            return Err(BriefError::NotOpen.into());
        }

        // A connection test has no row of its own to lock, so two starts take turns on the table...
        db::query!(tx, "LOCK TABLE ai_requests IN SHARE ROW EXCLUSIVE MODE")
            .statement()
            .await?;

        let is_running = AiRequest::query()
            .filter(AiRequest::status.eq(AiRequestStatus::Pending))
            .filter(AiRequest::purpose.eq(purpose))
            .filter(AiRequest::product_id.eq(product_id))
            .filter(AiRequest::content_id.eq(content_id))
            .exists()
            .await?;

        if is_running {
            return Err(AiRequestError::AlreadyRunning.into());
        }

        create!(AiRequest {
            purpose,
            product_id,
            content_id,
            prompt,
            status: if has_key {
                AiRequestStatus::Pending
            } else {
                AiRequestStatus::Failed
            },
            error: (!has_key).then_some(AiFailure::MissingKey),
        })
        .await
    })
    .await?;

    if has_key {
        let job = RunAiRequest {
            ai_request_id: request.id,
        };

        // A pending row without a job would refuse every later request for its target...
        if let Err(error) = job.dispatch().await {
            fail(request.id, AiFailure::Interrupted).await?;

            return Err(error);
        }
    }

    Ok(request)
}

/// Send a failed request again as a new row. A brief gets a new prompt, because its claims must
/// match the product as it is now.
pub async fn retry(request: &AiRequest) -> laravel::Result<AiRequest> {
    if !can_retry(request) {
        return Err(AiRequestError::CannotRetry.into());
    }

    let prompt = match request.purpose {
        AiPurpose::Brief => {
            let content = find_content(request.content_id).await?;
            let product = Product::find_or_fail(content.product_id).await?;

            brief_agent::prompt_for(&content, &product).await?
        }
        AiPurpose::Ideas | AiPurpose::Test => request.prompt.clone(),
    };

    start(request.purpose, request.product_id, request.content_id, &prompt).await
}

/// Store the answer of another AI chat, checked like an answer from the provider.
pub async fn paste(request: &AiRequest, answer: &str) -> laravel::Result<()> {
    let response = match request.purpose {
        AiPurpose::Ideas => read_answer::<IdeaOutput>(answer)?,
        AiPurpose::Brief => read_answer::<BriefPayload>(answer)?,
        AiPurpose::Test => return Err(AiRequestError::NothingToPaste.into()),
    };

    db::transaction(async |_| {
        lock_product(request.product_id).await?;

        let stored = update!(AiRequest::query()
            .filter(AiRequest::id.eq(request.id))
            .filter(AiRequest::status.is_in([AiRequestStatus::Pending, AiRequestStatus::Failed])) {
            status: AiRequestStatus::Pasted,
            response: Some(response.clone()),
            error: None::<AiFailure>,
        })
        .await?;

        if stored == 0 {
            return Err(AiRequestError::AlreadyAnswered.into());
        }

        use_answer(request, BriefSource::Pasted, response).await
    })
    .await
}

/// The whole prompt for another AI chat, or `None` when the request takes no pasted answer.
pub fn copy_text(request: &AiRequest) -> Option<String> {
    if !matches!(request.status, AiRequestStatus::Pending | AiRequestStatus::Failed) {
        return None;
    }

    let (instructions, schema) = match request.purpose {
        AiPurpose::Ideas => (IdeaAgent.instructions(), IdeaOutput::schema()),
        AiPurpose::Brief => (BriefAgent.instructions(), BriefPayload::schema()),
        AiPurpose::Test => return None,
    };

    Some(format!(
        "{instructions}\n\nBalas hanya dengan satu objek JSON yang sesuai skema ini, tanpa penjelasan:\n{schema}\n\nData:\n{}",
        request.prompt
    ))
}

/// Note the model just before it is called. `false` means the request no longer waits for an answer.
pub async fn mark_sent(id: u64, model: &str) -> laravel::Result<bool> {
    let marked = update!(AiRequest::query().filter(is_waiting(id)) { model: Some(model) }).await?;

    Ok(marked == 1)
}

/// Store the provider's answer, unless another one came first. A brief that breaks the rules fails, but its
/// text is kept so the owner can repair it.
pub async fn succeed(
    request: &AiRequest,
    response: Value,
    input_tokens: i32,
    output_tokens: i32,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        lock_product(request.product_id).await?;

        let is_valid = match request.purpose {
            AiPurpose::Brief => brief_problems(request, &serde_json::from_value(response.clone())?)
                .await?
                .is_empty(),
            AiPurpose::Ideas | AiPurpose::Test => true,
        };

        let stored = update!(AiRequest::query().filter(is_waiting(request.id)) {
            status: if is_valid {
                AiRequestStatus::Succeeded
            } else {
                AiRequestStatus::Failed
            },
            error: (!is_valid).then_some(AiFailure::InvalidOutput),
            response: Some(response.clone()),
            input_tokens: Some(input_tokens),
            output_tokens: Some(output_tokens),
        })
        .await?;

        if stored == 0 || !is_valid {
            return Ok(());
        }

        match use_answer(request, BriefSource::Ai, response).await {
            // The content moved on while the provider was thinking, so nothing needs this brief...
            Err(error) if error.downcast_ref() == Some(&BriefError::NotOpen) => Ok(()),
            result => result,
        }
    })
    .await
}

pub async fn fail(id: u64, failure: AiFailure) -> laravel::Result<()> {
    update!(AiRequest::query().filter(is_waiting(id)) {
        status: AiRequestStatus::Failed,
        error: Some(failure),
    })
    .await?;

    Ok(())
}

/// The rules a brief answer breaks, for asking the provider again.
pub async fn brief_problems(request: &AiRequest, payload: &BriefPayload) -> laravel::Result<Vec<Problem>> {
    brief::problems_for(&find_content(request.content_id).await?, payload).await
}

/// The newest brief request of a content while the owner still waits for it or has to act on it.
pub async fn open_brief_request(content: &Content) -> laravel::Result<Option<AiRequest>> {
    let Some(request) = brief_requests(content).first().await? else {
        return Ok(None);
    };
    let is_open = match request.status {
        AiRequestStatus::Pending => true,
        AiRequestStatus::Failed => is_after_newest_brief(&request, content).await?,
        AiRequestStatus::Succeeded | AiRequestStatus::Pasted => false,
    };

    Ok(is_open.then_some(request))
}

/// The draft that waits for the owner's repair, unless a later version made it irrelevant.
pub async fn open_brief_draft(content: &Content) -> laravel::Result<Option<BriefPayload>> {
    match newest_draft(content).await? {
        Some(request) if is_after_newest_brief(&request, content).await? => read_draft(request),
        _ => Ok(None),
    }
}

/// The newest draft, also after a later version. The repair form must not disappear under the owner.
pub async fn brief_draft(content: &Content) -> laravel::Result<Option<BriefPayload>> {
    match newest_draft(content).await? {
        Some(request) => read_draft(request),
        None => Ok(None),
    }
}

/// The newest brief answer that failed the rules, also when a later request failed without one.
async fn newest_draft(content: &Content) -> laravel::Result<Option<AiRequest>> {
    brief_requests(content)
        .filter(AiRequest::status.eq(AiRequestStatus::Failed))
        .filter(AiRequest::response.is_not_null())
        .first()
        .await
}

fn read_draft(request: AiRequest) -> laravel::Result<Option<BriefPayload>> {
    Ok(request.response.map(serde_json::from_value).transpose()?)
}

fn brief_requests(content: &Content) -> Builder<AiRequest> {
    AiRequest::query()
        .filter(AiRequest::content_id.eq(content.id))
        .filter(AiRequest::purpose.eq(AiPurpose::Brief))
        .order_by(AiRequest::id.desc())
}

async fn is_after_newest_brief(request: &AiRequest, content: &Content) -> laravel::Result<bool> {
    let newest = content.briefs().order_by(Brief::version.desc()).first().await?;

    Ok(newest.is_none_or(|brief| request.updated_at > brief.created_at))
}

async fn lock_product(product_id: Option<u64>) -> laravel::Result<()> {
    match product_id {
        Some(product_id) => Product::lock(product_id).await,
        None => Ok(()),
    }
}

/// Create what the answer is for, in the transaction that accepts it, so it happens exactly once.
async fn use_answer(request: &AiRequest, source: BriefSource, response: Value) -> laravel::Result<()> {
    match (request.purpose, request.product_id) {
        (AiPurpose::Ideas, Some(product_id)) => {
            let product = Product::find_or_fail(product_id).await?;

            ideas::store(&product, &request.prompt, serde_json::from_value(response)?).await
        }
        (AiPurpose::Ideas, None) => Err(laravel::Error::msg("an idea request needs a product")),
        (AiPurpose::Brief, _) => {
            let content = find_content(request.content_id).await?;

            let payload = serde_json::from_value(response)?;

            // On the heap, because deeply nested futures overflow the stack of a debug build...
            Box::pin(brief::store(content.id, source, &payload)).await.map(drop)
        }
        (AiPurpose::Test, _) => Ok(()),
    }
}

async fn find_content(content_id: Option<u64>) -> laravel::Result<Content> {
    let content_id = content_id.ok_or_else(|| laravel::Error::msg("a brief request needs a content"))?;

    Content::find_or_fail(content_id).await
}

/// Only a waiting request takes an answer or a failure, so whichever comes first stays.
fn is_waiting(id: u64) -> Condition {
    AiRequest::id.eq(id) & AiRequest::status.eq(AiRequestStatus::Pending)
}

/// Asking an exhausted quota again only fails again. A connection test has its own button.
fn can_retry(request: &AiRequest) -> bool {
    request.status == AiRequestStatus::Failed
        && request.error != Some(AiFailure::Quota)
        && request.purpose != AiPurpose::Test
}

/// Read the JSON object inside a chat answer, which often has text or a code fence around it.
fn read_answer<T: Schema + Serialize + DeserializeOwned>(answer: &str) -> laravel::Result<Value> {
    let object = answer
        .find('{')
        .zip(answer.rfind('}'))
        .and_then(|(start, end)| answer.get(start..=end))
        .ok_or(AiRequestError::NotJson)?;
    let value: Value = serde_json::from_str(object).map_err(|_| AiRequestError::NotJson)?;
    let output: T = serde_json::from_value(value).map_err(|_| AiRequestError::WrongShape)?;

    output.validate().map_err(|_| AiRequestError::WrongShape)?;

    Ok(serde_json::to_value(output)?)
}
