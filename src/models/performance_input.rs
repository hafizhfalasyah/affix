use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::Content;

/// Cumulative figures typed in by hand. The latest row is the current value.
#[model]
pub struct PerformanceInput {
    pub id: u64,
    pub content_id: u64,
    pub retention_3s_percent: Option<Decimal>,
    pub avg_watch_sec: Option<Decimal>,
    #[default]
    pub product_clicks: i32,
    #[default]
    pub orders: i32,
    #[default]
    pub commission_idr: i64,
    #[default]
    pub recorded_at: Timestamp,

    #[belongs_to]
    pub content: BelongsTo<Content>,
}

#[factory(PerformanceInput)]
pub struct PerformanceInputFactory;

impl PerformanceInputFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<PerformanceInput> {
        create!(PerformanceInput {
            content: Content::factory(),
        })
    }
}
