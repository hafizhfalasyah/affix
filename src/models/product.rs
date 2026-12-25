use laravel::db::{self, col};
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
#[laravel::input]
#[derive(Clone, Debug, Default, PartialEq, Serialize, db::Json)]
#[serde(default)]
pub struct ProductFacts {
    #[validate(max_items(30), each(required, max_length(200)).label("colors"), label = "colors")]
    pub colors: Vec<String>,
    #[validate(max_items(30), each(required, max_length(200)).label("materials"), label = "materials")]
    pub materials: Vec<String>,
    #[validate(max_items(30), each(required, max_length(200)).label("sizes"), label = "sizes")]
    pub sizes: Vec<String>,
    #[validate(max_items(30), each(required, max_length(200)).label("features"), label = "features")]
    pub features: Vec<String>,
    #[validate(max_length(5000), label = "size chart")]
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

impl Product {
    /// Load a product and lock its row until the transaction ends, so two requests take turns.
    pub async fn find_locked(id: u64) -> laravel::Result<Self> {
        // Model queries cannot lock, so lock the row first and then load it.
        db::table("products")
            .filter(col("id").eq(id))
            .lock_for_update()
            .value::<i64>("id")
            .await?;

        Self::find_or_fail(id).await
    }

    /// Whole rupiah for one order, rounded down.
    pub fn commission_per_order(&self) -> i64 {
        let commission = Decimal::from(self.price_idr) * &self.commission_percent / Decimal::from(100);

        // At most 100% of the price, so it always fits...
        commission.to_i64().unwrap_or_default()
    }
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
