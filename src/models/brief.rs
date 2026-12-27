use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{Content, Mode};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BriefSource {
    Ai,
    Pasted,
    Edited,
}

#[model]
pub struct Brief {
    pub id: u64,
    pub content_id: u64,
    pub version: i16,
    pub mode: Mode,
    pub source: BriefSource,
    pub payload: Value,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,

    #[belongs_to]
    pub content: BelongsTo<Content>,
}

/// The specification's example, with a claim that holds for every product.
fn valid_payload() -> Value {
    let mut payload: Value = serde_json::from_str(include_str!("../../tests/fixtures/brief_manual.json"))
        .expect("the fixture is valid JSON");

    payload["claims_used"] = json!([{ "claim": "Harga sesuai halaman produk", "source": "price_idr" }]);

    payload
}

#[factory(Brief)]
pub struct BriefFactory;

impl BriefFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Brief> {
        create!(Brief {
            content: Content::factory(),
            version: 1,
            mode: Mode::Manual,
            source: BriefSource::Pasted,
            payload: valid_payload(),
        })
    }
}
