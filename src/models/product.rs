use laravel::db;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{AiRequest, Content, Cost, MediaFile, TrendReference};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MaterialSource {
    None,
    Sample,
    Purchased,
    SellerFootage,
}

/// Facts copied from the product page, the only basis for claims.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, db::Json)]
#[serde(default)]
pub struct ProductFacts {
    pub colors: Vec<String>,
    pub materials: Vec<String>,
    pub sizes: Vec<String>,
    pub features: Vec<String>,
    pub size_chart: Option<String>,
}

#[model]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub category: String,
    pub url: String,
    pub shop_name: Option<String>,
    pub price_idr: i64,
    pub commission_percent: Decimal,
    pub rating: Option<Decimal>,
    pub sold_count: Option<i32>,
    #[default]
    pub facts: ProductFacts,
    pub buyer_notes: Option<String>,
    #[default]
    pub material_source: MaterialSource,
    pub permission_note: Option<String>,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub trend_references: HasMany<TrendReference>,
    #[has_many]
    pub contents: HasMany<Content>,
    #[has_many]
    pub media_files: HasMany<MediaFile>,
    #[has_many]
    pub ai_requests: HasMany<AiRequest>,
    #[has_many]
    pub costs: HasMany<Cost>,
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            name: fake.sentence(),
            category: "Kaos",
            url: fake.unique().url(),
            price_idr: fake.number(50_000..=300_000),
            commission_percent: fake.decimal(1..=20, 2),
        })
    }
}
