use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Content;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MetricSource {
    Api,
    Manual,
}

/// Cumulative counts. The latest row is the current value, so rows are never summed.
#[model]
pub struct MetricSnapshot {
    pub id: u64,
    pub content_id: u64,
    pub source: MetricSource,
    pub views: i64,
    pub likes: i64,
    pub comments: i64,
    pub shares: i64,
    #[default]
    pub captured_at: Timestamp,

    #[belongs_to]
    pub content: BelongsTo<Content>,
}

#[factory(MetricSnapshot)]
pub struct MetricSnapshotFactory;

impl MetricSnapshotFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MetricSnapshot> {
        create!(MetricSnapshot {
            content: Content::factory(),
            source: MetricSource::Manual,
            views: fake.number(200..=50_000),
            likes: fake.number(0..=5_000),
            comments: fake.number(0..=500),
            shares: fake.number(0..=500),
        })
    }
}
