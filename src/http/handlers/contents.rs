use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::domain::ai_requests::{AiRequestView, open_brief_draft, open_brief_request};
use crate::domain::brief::{is_open, material_warning, problems_for};
use crate::domain::content_status::{available_actions, mode_lock};
use crate::http::handlers::briefs::BriefDetail;
use crate::models::{Brief, Content, ContentStatus, Mode, Product};

#[derive(Serialize)]
struct ContentDetail {
    id: u64,
    title: String,
    angle: String,
    rationale: String,
    objective_label: &'static str,
    format_label: &'static str,
    hook_type_label: &'static str,
    status: ContentStatus,
    status_label: &'static str,
    mode_label: Option<&'static str>,
    score: i16,
    product_id: u64,
    product_name: String,
}

/// The product values behind a score.
#[derive(Serialize)]
struct Basis {
    commission_idr: i64,
    sold_count: Option<i32>,
    rating: Option<Decimal>,
    material_label: &'static str,
}

#[derive(Serialize)]
struct SimilarContent {
    id: u64,
    title: String,
}

#[derive(Serialize)]
struct BriefVersion {
    id: u64,
    version: i16,
    source_label: &'static str,
    created_at: Timestamp,
    is_active: bool,
}

#[derive(Serialize)]
struct ModeOption {
    value: Mode,
    label: &'static str,
    locked_reason: Option<String>,
}

const MAX_VERSIONS: u64 = 20;

pub async fn show(content: Content) -> laravel::Result<Page> {
    let product = Product::find_or_fail(content.product_id).await?;
    let similar_to = content.similar_to().first().await?.map(|similar| SimilarContent {
        id: similar.id,
        title: similar.title,
    });
    let material_warning = material_warning(&product);
    // A picked content keeps its score, so today's product data no longer explains it...
    let basis = match content.status {
        ContentStatus::Idea | ContentStatus::Rejected => Some(Basis {
            commission_idr: product.commission_per_order(),
            sold_count: product.sold_count,
            rating: product.rating,
            material_label: product.material_source.label(),
        }),
        _ => None,
    };
    let brief = content
        .briefs()
        .filter(Brief::is_active.eq(true))
        .first()
        .await?
        .map(|brief| BriefDetail::new(brief, material_warning))
        .transpose()?;
    let versions: Vec<_> = content
        .briefs()
        .order_by(Brief::version.desc())
        .limit(MAX_VERSIONS)
        .get()
        .await?
        .into_iter()
        .map(|brief| BriefVersion {
            id: brief.id,
            version: brief.version,
            source_label: brief.source.label(),
            created_at: brief.created_at,
            is_active: brief.is_active,
        })
        .collect();
    let can_change_brief = is_open(&content);
    let brief_request = if can_change_brief {
        open_brief_request(&content).await?
    } else {
        None
    };
    let mut draft_problems = None;

    if can_change_brief && let Some(draft) = open_brief_draft(&content).await? {
        draft_problems = Some(problems_for(&content, &draft).await?);
    }

    let actions = available_actions(&content).await?;
    let mut mode_options = Vec::new();

    for mode in Mode::VARIANTS {
        mode_options.push(ModeOption {
            value: *mode,
            label: mode.label(),
            locked_reason: mode_lock(*mode).await?,
        });
    }

    Ok(inertia::render(
        "Contents/Show",
        props! {
            breakdown => content.score_breakdown,
            basis,
            similar_to,
            actions,
            mode_options,
            brief,
            versions,
            can_change_brief,
            material_warning,
            draft_problems,
            brief_request => brief_request.as_ref().map(AiRequestView::from),
            content => ContentDetail {
                id: content.id,
                title: content.title,
                angle: content.angle,
                rationale: content.rationale,
                objective_label: content.objective.label(),
                format_label: content.format.label(),
                hook_type_label: content.hook_type.label(),
                status: content.status,
                status_label: content.status.label(),
                mode_label: content.mode.map(Mode::label),
                score: content.score,
                product_id: product.id,
                product_name: product.name,
            },
        },
    ))
}
