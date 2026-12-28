use laravel::db::Builder;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::domain::ai_requests::{AiRequestView, open_brief_draft, open_brief_request};
use crate::domain::brief::{is_open, material_warning, problems_for};
use crate::domain::content_status::{available_actions, mode_lock, required_checks, ticked_checks};
use crate::domain::slots;
use crate::http::handlers::briefs::BriefDetail;
use crate::models::{
    Brief, Content, ContentStatus, ContentStatusLog, MediaFile, MediaKind, Mode, Product, ProductOption,
};
use crate::services::telegram::{self, delivery};

/// The board's groups in order. Unpicked ideas have their own page.
const BOARD: [ContentStatus; 8] = [
    ContentStatus::Selected,
    ContentStatus::Briefed,
    ContentStatus::Producing,
    ContentStatus::Review,
    ContentStatus::Scheduled,
    ContentStatus::Published,
    ContentStatus::Evaluated,
    ContentStatus::Archived,
];

const MAX_GROUP_ROWS: u64 = 10;
const MAX_VERSIONS: u64 = 20;
const MAX_HISTORY: u64 = 50;

#[laravel::query]
pub struct Filters {
    status: Option<ContentStatus>,
    mode: Option<Mode>,
    product: Option<u64>,
}

#[derive(Serialize)]
struct ContentRow {
    id: u64,
    title: String,
    product_name: String,
    mode_label: Option<&'static str>,
    planned_at: Option<Timestamp>,
    published_at: Option<Timestamp>,
}

impl From<Content> for ContentRow {
    fn from(content: Content) -> Self {
        Self {
            id: content.id,
            product_name: content.product.name.clone(),
            mode_label: content.mode.map(Mode::label),
            planned_at: content.planned_at,
            published_at: content.published_at,
            title: content.title,
        }
    }
}

#[derive(Serialize)]
struct Group {
    status: ContentStatus,
    label: &'static str,
    count: u64,
    contents: Vec<ContentRow>,
}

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
    planned_at: Option<Timestamp>,
    published_at: Option<Timestamp>,
    tiktok_url: Option<String>,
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

#[derive(Serialize)]
struct FinalVideo {
    id: u64,
    original_name: String,
    size_bytes: i64,
    created_at: Timestamp,
}

#[derive(Serialize)]
struct CheckItem {
    key: &'static str,
    text: &'static str,
    is_checked: bool,
}

#[derive(Serialize)]
struct StatusChange {
    id: u64,
    from_label: Option<&'static str>,
    to_label: &'static str,
    mode_label: Option<&'static str>,
    note: Option<String>,
    created_at: Timestamp,
}

/// Every group with its first contents, or one whole group.
pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let status = filters.status.filter(|status| BOARD.contains(status));
    let product = match filters.product {
        Some(id) => Product::find(id).await?,
        None => None,
    };
    let product_id = product.as_ref().map(|product| product.id);
    let listed = |status| listed(status, filters.mode, product_id);
    let mut groups = Vec::new();
    let mut contents = None;

    if let Some(status) = status {
        contents = Some(
            listed(status)
                .paginate(20)
                .await?
                .with_query_string()
                .map(ContentRow::from),
        );
    } else {
        for status in BOARD {
            groups.push(Group {
                status,
                label: status.label(),
                count: listed(status).count().await?,
                contents: listed(status)
                    .limit(MAX_GROUP_ROWS)
                    .get()
                    .await?
                    .into_iter()
                    .map(ContentRow::from)
                    .collect(),
            });
        }
    }

    Ok(inertia::render(
        "Contents/Index",
        props! {
            groups,
            contents,
            status,
            status_label => status.map(ContentStatus::label),
            mode => filters.mode,
            product_options => Product::options(product_id).await?,
            product => product.as_ref().map(ProductOption::from),
        },
    ))
}

/// The contents of one status: the next video first, then the newest.
fn listed(status: ContentStatus, mode: Option<Mode>, product_id: Option<u64>) -> Builder<Content> {
    let mut contents = Content::query()
        .filter(Content::status.eq(status))
        .with(Content::product);

    if let Some(mode) = mode {
        contents = contents.filter(Content::mode.eq(mode));
    }

    if let Some(product_id) = product_id {
        contents = contents.filter(Content::product_id.eq(product_id));
    }

    match status {
        ContentStatus::Scheduled => contents.order_by(Content::planned_at.asc()),
        ContentStatus::Published | ContentStatus::Evaluated => contents.order_by(Content::published_at.desc()),
        _ => contents.order_by(Content::updated_at.desc()),
    }
    .order_by(Content::id.desc())
}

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
    let delivery = match &brief {
        Some(brief) => delivery::view(brief.id).await?,
        None => None,
    };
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

    let video = content
        .media_files()
        .filter(MediaFile::kind.eq(MediaKind::FinalVideo))
        .filter(MediaFile::is_current.eq(true))
        .first()
        .await?
        .map(|video| FinalVideo {
            id: video.id,
            original_name: video.original_name,
            size_bytes: video.size_bytes,
            created_at: video.created_at,
        });
    let mut checks = Vec::new();
    let mut suggested_slot = None;

    if content.status == ContentStatus::Review {
        let ticked = ticked_checks(content.id).await?;
        let taken: Vec<_> = Content::query()
            .filter(Content::status.eq(ContentStatus::Scheduled))
            .pluck(Content::planned_at)
            .await?
            .into_iter()
            .flatten()
            .collect();

        checks.extend(required_checks(content.uses_ai_media).map(|check| CheckItem {
            key: check.key,
            text: check.text,
            is_checked: ticked.iter().any(|key| key == check.key),
        }));
        suggested_slot = Some(slots::next_free(laravel::now().timestamp(), &taken)?);
    }

    let history: Vec<_> = content
        .status_logs()
        .order_by(ContentStatusLog::id.desc())
        .limit(MAX_HISTORY)
        .get()
        .await?
        .into_iter()
        .map(|log| StatusChange {
            id: log.id,
            from_label: log.from_status.map(ContentStatus::label),
            to_label: log.to_status.label(),
            mode_label: log.mode.map(Mode::label),
            note: log.note,
            created_at: log.created_at,
        })
        .collect();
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
            telegram => telegram::connection().await?,
            delivery,
            versions,
            video,
            checks,
            suggested_slot,
            history,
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
                planned_at: content.planned_at,
                published_at: content.published_at,
                tiktok_url: content.tiktok_url,
            },
        },
    ))
}
