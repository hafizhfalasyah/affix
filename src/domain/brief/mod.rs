//! The only creator of briefs. Every change is a new version, and only a valid one becomes active.

mod payload;
mod text;
mod validation;

use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};

use crate::domain::content_status::{Action, transition};
use crate::models::{Brief, BriefSource, Content, ContentStatus, MaterialSource, Mode, Product};

pub use payload::{BriefPayload, ClaimSource};
pub use text::{CopyText, Section, sections};
pub use validation::{Problem, problems};

/// Why a brief was refused, in words the owner can act on.
#[derive(Clone, Debug, PartialEq, thiserror::Error, Status)]
pub enum BriefError {
    #[error("Brief hanya bisa diubah pada konten manual berstatus Terpilih, Brief siap, atau Produksi.")]
    #[status(409)]
    NotOpen,

    #[error("Brief sudah berubah sejak halaman ini dibuka. Muat ulang halaman, lalu coba lagi.")]
    #[status(409)]
    Changed,

    #[error("{}", .0.iter().map(|problem| problem.message.as_str()).collect::<Vec<_>>().join("\n"))]
    #[status(422)]
    Invalid(Vec<Problem>),
}

/// Whether the content may still get a new brief.
pub fn is_open(content: &Content) -> bool {
    content.mode == Some(Mode::Manual)
        && matches!(
            content.status,
            ContentStatus::Selected | ContentStatus::Briefed | ContentStatus::Producing
        )
}

/// Why production cannot start yet, and how to get material. It follows today's product data, not the brief.
pub fn material_warning(product: &Product) -> Option<&'static str> {
    (product.material_source == MaterialSource::None).then_some(
        "Produksi belum bisa dimulai karena bahan rekaman belum ada. Minta sampel gratis lewat TikTok Shop, beli satu, atau minta rekaman dan izin tertulis dari penjual. Setelah itu, ubah sumber bahan di halaman produk.",
    )
}

/// The rules a payload breaks for this content and today's product data.
pub async fn problems_for(content: &Content, payload: &BriefPayload) -> laravel::Result<Vec<Problem>> {
    let product = Product::find_or_fail(content.product_id).await?;

    Ok(problems(payload, &product, content.target_duration_sec))
}

/// Make an AI answer the active version.
pub async fn store(content_id: u64, source: BriefSource, payload: &BriefPayload) -> laravel::Result<Brief> {
    db::transaction(async |_| {
        let (content, active) = lock_open(content_id).await?;

        add_version(&content, active, source, payload).await
    })
    .await
}

/// Make the owner's text the active version. `based_on` is the version that was active when they started.
pub async fn edit(content_id: u64, based_on: Option<i16>, payload: &BriefPayload) -> laravel::Result<Brief> {
    db::transaction(async |_| {
        let (content, active) = lock_open(content_id).await?;

        if active.as_ref().map(|brief| brief.version) != based_on {
            return Err(BriefError::Changed.into());
        }

        add_version(&content, active, BriefSource::Edited, payload).await
    })
    .await
}

/// Use another hook. The first scene films the hook, so its action and texts change with it.
pub async fn choose_hook(content_id: u64, based_on: i16, hook: u8) -> laravel::Result<Brief> {
    db::transaction(async |_| {
        let (content, active) = lock_open(content_id).await?;
        let active = active
            .filter(|brief| brief.version == based_on)
            .ok_or(BriefError::Changed)?;
        let mut payload: BriefPayload = serde_json::from_value(active.payload.clone())?;

        payload.chosen_hook = hook;

        if let (Some(hook), Some(scene)) = (payload.hooks.get(usize::from(hook)), payload.scenes.first_mut()) {
            scene.action.clone_from(&hook.visual);
            scene.on_screen_text.clone_from(&hook.text);
            scene.narration.clone_from(&hook.text);
        }

        add_version(&content, Some(active), BriefSource::Edited, &payload).await
    })
    .await
}

/// Lock the product, then the content, so neither the facts nor the active version change meanwhile.
async fn lock_open(content_id: u64) -> laravel::Result<(Content, Option<Brief>)> {
    let content = Content::find_or_fail(content_id).await?;

    Product::lock(content.product_id).await?;

    let content = Content::find_locked(content_id).await?;

    if !is_open(&content) {
        return Err(BriefError::NotOpen.into());
    }

    let active = content.briefs().filter(Brief::is_active.eq(true)).first().await?;

    Ok((content, active))
}

async fn add_version(
    content: &Content,
    active: Option<Brief>,
    source: BriefSource,
    payload: &BriefPayload,
) -> laravel::Result<Brief> {
    let problems = problems_for(content, payload).await?;

    if !problems.is_empty() {
        return Err(BriefError::Invalid(problems).into());
    }

    if let Some(mut active) = active {
        update!(active { is_active: false }).await?;
    }

    let latest = content.briefs().max(Brief::version).await?.unwrap_or(0);
    let brief = create!(Brief {
        content,
        version: latest + 1,
        mode: Mode::Manual,
        source,
        payload: serde_json::to_value(payload)?,
    })
    .await?;

    if content.status == ContentStatus::Selected {
        // On the heap, because deeply nested futures overflow the stack of a debug build...
        Box::pin(transition(content.id, Action::ConfirmBrief)).await?;
    }

    Ok(brief)
}
