use laravel::ai::Schema;
use laravel::db::{self, col};
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{
    AiRequest, Brief, ContentStatusLog, Cost, Evaluation, MediaFile, MetricSnapshot, PerformanceInput, Product,
};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, Schema)]
#[serde(rename_all = "snake_case")]
pub enum Objective {
    Sales,
    Reach,
    Trust,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, Schema)]
#[serde(rename_all = "snake_case")]
pub enum ContentFormat {
    ProductTest,
    OutfitIdeas,
    Comparison,
    DetailReview,
    ProblemSolution,
    SizeGuide,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, Schema)]
#[serde(rename_all = "snake_case")]
pub enum HookType {
    Question,
    BoldClaim,
    Demonstration,
    Mistake,
    Price,
    BeforeAfter,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Manual,
    Ai,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ContentStatus {
    Idea,
    Rejected,
    Selected,
    Briefed,
    Producing,
    Review,
    Scheduled,
    Published,
    Evaluated,
    Archived,
}

/// The four parts of a content's score, 0 to 25 each.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct ScoreBreakdown {
    pub commission: i16,
    pub demand: i16,
    pub material: i16,
    pub visual: i16,
    pub visual_reason: String,
}

#[model]
pub struct Content {
    pub id: u64,
    pub product_id: u64,
    pub title: String,
    pub angle: String,
    pub rationale: String,
    pub objective: Objective,
    pub format: ContentFormat,
    pub hook_type: HookType,
    pub mode: Option<Mode>,
    #[default]
    pub status: ContentStatus,
    pub score: i16,
    pub score_breakdown: ScoreBreakdown,
    pub similar_to_id: Option<u64>,
    #[default]
    pub target_duration_sec: i16,
    #[default]
    pub uses_ai_media: bool,
    pub planned_at: Option<Timestamp>,
    pub published_at: Option<Timestamp>,
    pub tiktok_url: Option<String>,
    pub tiktok_video_id: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub similar_to: BelongsTo<Option<Content>>,
    #[has_many]
    pub status_logs: HasMany<ContentStatusLog>,
    #[has_many]
    pub briefs: HasMany<Brief>,
    #[has_many]
    pub media_files: HasMany<MediaFile>,
    #[has_many]
    pub ai_requests: HasMany<AiRequest>,
    #[has_many]
    pub metric_snapshots: HasMany<MetricSnapshot>,
    #[has_many]
    pub performance_inputs: HasMany<PerformanceInput>,
    #[has_many]
    pub costs: HasMany<Cost>,
    #[has_one]
    pub evaluation: HasOne<Option<Evaluation>>,
}

impl Content {
    /// Lock a content and load it, because model queries cannot lock.
    pub async fn find_locked(id: u64) -> laravel::Result<Self> {
        db::table("contents")
            .filter(col("id").eq(id))
            .lock_for_update()
            .value::<i64>("id")
            .await?;

        Self::find_or_fail(id).await
    }
}

#[factory(Content)]
pub struct ContentFactory;

impl ContentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Content> {
        create!(Content {
            product: Product::factory(),
            title: fake.sentence(),
            angle: fake.sentence(),
            rationale: fake.sentence(),
            objective: Objective::Sales,
            format: ContentFormat::ProductTest,
            hook_type: HookType::Question,
            score: 61,
            score_breakdown: (ScoreBreakdown {
                commission: 18,
                demand: 18,
                material: 10,
                visual: 15,
                visual_reason: fake.sentence(),
            }),
        })
    }
}
