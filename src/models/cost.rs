use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::{Content, Product};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CostKind {
    ProductPurchase,
    AiVideo,
    AiText,
    Tool,
    Other,
}

#[model]
pub struct Cost {
    pub id: u64,
    pub product_id: Option<u64>,
    pub content_id: Option<u64>,
    pub kind: CostKind,
    pub amount_idr: i64,
    pub incurred_on: Date,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Option<Product>>,
    #[belongs_to]
    pub content: BelongsTo<Option<Content>>,
}

#[factory(Cost)]
pub struct CostFactory;

impl CostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Cost> {
        create!(Cost {
            kind: CostKind::Other,
            amount_idr: fake.number(10_000..=300_000),
            incurred_on: fake.past_date(30.days()),
        })
    }
}
