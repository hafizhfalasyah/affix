use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, invalid};
use serde::Serialize;

use crate::domain::ai_requests::brief_draft;
use crate::domain::brief::{self, BriefError, BriefPayload, ClaimSource, CopyText};
use crate::http::handlers::{beside_field, contents};
use crate::models::{Brief, Content, Product};

/// The form sends the whole brief as one JSON string, because the framework would turn its blank fields into
/// null and refuse them before our own rules can name the scene.
#[laravel::input]
#[validate(authenticated)]
pub struct BriefForm {
    version: Option<i16>,
    #[validate(required, max_length(50_000), label = "brief")]
    payload: String,
}

/// One version with everything its page shows.
#[derive(Serialize)]
pub struct BriefDetail {
    pub id: u64,
    version: i16,
    source_label: &'static str,
    created_at: Timestamp,
    is_active: bool,
    payload: BriefPayload,
    /// One label per claim, in the same order.
    claim_labels: Vec<&'static str>,
    copy_text: CopyText,
}

impl BriefDetail {
    pub fn new(brief: Brief, material_warning: Option<&str>) -> laravel::Result<Self> {
        let payload: BriefPayload = serde_json::from_value(brief.payload)?;

        Ok(Self {
            id: brief.id,
            version: brief.version,
            source_label: brief.source.label(),
            created_at: brief.created_at,
            is_active: brief.is_active,
            claim_labels: payload.claims_used.iter().map(|claim| claim.source.label()).collect(),
            copy_text: CopyText::new(&payload, material_warning),
            payload,
        })
    }
}

#[derive(Serialize)]
struct SourceOption {
    value: ClaimSource,
    label: &'static str,
    is_filled: bool,
}

pub async fn show(brief: Brief) -> laravel::Result<Page> {
    let content = Content::find_or_fail(brief.content_id).await?;
    let product = Product::find_or_fail(content.product_id).await?;
    let material_warning = brief::material_warning(&product);

    Ok(inertia::render(
        "Briefs/Show",
        props! {
            brief => BriefDetail::new(brief, material_warning)?,
            material_warning,
            can_change_brief => brief::is_open(&content),
            content_id => content.id,
            title => content.title,
        },
    ))
}

/// Repair the brief that failed the rules.
pub async fn create(content: Content) -> laravel::Result<Page> {
    match brief_draft(&content).await? {
        Some(draft) => form(content, draft).await,
        None => Err(laravel::abort(404)),
    }
}

/// Start a new version from any earlier one.
pub async fn edit(brief: Brief) -> laravel::Result<Page> {
    let content = Content::find_or_fail(brief.content_id).await?;

    form(content, serde_json::from_value(brief.payload)?).await
}

async fn form(content: Content, payload: BriefPayload) -> laravel::Result<Page> {
    if !brief::is_open(&content) {
        return Err(BriefError::NotOpen.into());
    }

    let product = Product::find_or_fail(content.product_id).await?;
    let active = content.briefs().filter(Brief::is_active.eq(true)).first().await?;
    let sources: Vec<_> = ClaimSource::VARIANTS
        .iter()
        .map(|source| SourceOption {
            value: *source,
            label: source.label(),
            is_filled: source.is_filled(&product),
        })
        .collect();

    Ok(inertia::render(
        "Briefs/Edit",
        props! {
            problems => brief::problems(&payload, &product, content.target_duration_sec),
            payload,
            sources,
            version => active.map(|brief| brief.version),
            target_duration_sec => content.target_duration_sec,
            content_id => content.id,
            title => content.title,
        },
    ))
}

pub async fn store(content: Content, Valid(form): Valid<BriefForm>) -> laravel::Result<Redirect> {
    let Ok(payload) = serde_json::from_str::<BriefPayload>(&form.payload) else {
        invalid!(payload => "Isi brief tidak lengkap. Muat ulang halaman, lalu coba lagi.");
    };

    brief::edit(content.id, form.version, &payload)
        .await
        .map_err(|error| match error.downcast_ref() {
            Some(BriefError::Invalid(problems)) => {
                let mut errors = InvalidInput::new();

                for problem in problems {
                    errors.add(&problem.field, &problem.message);
                }

                errors.into()
            }
            _ => beside_field("payload", error),
        })?;
    inertia::flash("notice", "Brief disimpan sebagai versi baru.")?;

    Ok(redirect!(contents::show, &content))
}
