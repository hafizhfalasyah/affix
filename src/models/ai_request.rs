use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{Content, Product};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AiPurpose {
    Ideas,
    Brief,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AiRequestStatus {
    Pending,
    Succeeded,
    Failed,
    Pasted,
}

#[model]
pub struct AiRequest {
    pub id: u64,
    pub purpose: AiPurpose,
    pub product_id: Option<u64>,
    pub content_id: Option<u64>,
    pub model: Option<String>,
    #[default]
    pub status: AiRequestStatus,
    pub prompt: String,
    pub response: Option<Value>,
    pub error: Option<String>,
    pub input_tokens: Option<i32>,
    pub output_tokens: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Option<Product>>,
    #[belongs_to]
    pub content: BelongsTo<Option<Content>>,
}

#[factory(AiRequest)]
pub struct AiRequestFactory;

impl AiRequestFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AiRequest> {
        create!(AiRequest {
            purpose: AiPurpose::Ideas,
            product: Product::factory(),
            prompt: fake.paragraph(),
        })
    }
}
