//! Requests to the text AI. Each one is recorded first, sent by a job, and answered once.

use laravel::ai::{Agent, Schema};
use laravel::config::ai::{Ai, ProviderConfig};
use laravel::db::{self, Condition};
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::time::Timestamp;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::ai::agents::idea_agent::{IdeaAgent, IdeaOutput};
use crate::domain::ideas;
use crate::jobs::RunAiRequest;
use crate::models::{AiFailure, AiPurpose, AiRequest, AiRequestStatus, Product};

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

/// Send a failed request again as a new row with the same prompt.
pub async fn retry(request: &AiRequest) -> laravel::Result<AiRequest> {
    if !can_retry(request) {
        return Err(AiRequestError::CannotRetry.into());
    }

    start(request.purpose, request.product_id, request.content_id, &request.prompt).await
}

/// Store the answer of another AI chat, checked like an answer from the provider.
pub async fn paste(request: &AiRequest, answer: &str) -> laravel::Result<()> {
    let response = match request.purpose {
        AiPurpose::Ideas => read_answer::<IdeaOutput>(answer)?,
        AiPurpose::Brief | AiPurpose::Test => return Err(AiRequestError::NothingToPaste.into()),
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

        use_answer(request, response).await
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
        AiPurpose::Brief | AiPurpose::Test => return None,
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

/// Store the provider's answer, unless another one came first.
pub async fn succeed(
    request: &AiRequest,
    response: Value,
    input_tokens: i32,
    output_tokens: i32,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        lock_product(request.product_id).await?;

        let stored = update!(AiRequest::query().filter(is_waiting(request.id)) {
            status: AiRequestStatus::Succeeded,
            response: Some(response.clone()),
            input_tokens: Some(input_tokens),
            output_tokens: Some(output_tokens),
        })
        .await?;

        if stored == 0 {
            return Ok(());
        }

        use_answer(request, response).await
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

async fn lock_product(product_id: Option<u64>) -> laravel::Result<()> {
    match product_id {
        Some(product_id) => Product::lock(product_id).await,
        None => Ok(()),
    }
}

/// Create what the answer is for, in the transaction that accepts it, so it happens exactly once.
async fn use_answer(request: &AiRequest, response: Value) -> laravel::Result<()> {
    match (request.purpose, request.product_id) {
        (AiPurpose::Ideas, Some(product_id)) => {
            let product = Product::find_or_fail(product_id).await?;

            ideas::store(&product, &request.prompt, serde_json::from_value(response)?).await
        }
        (AiPurpose::Ideas, None) => Err(laravel::Error::msg("an idea request needs a product")),
        (AiPurpose::Brief | AiPurpose::Test, _) => Ok(()),
    }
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
