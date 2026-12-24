use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{Content, Product};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    ProductPhoto,
    RawClip,
    FinalVideo,
    AiImage,
    AiClip,
    Audio,
}

/// Belongs to either a product or a content, never both.
#[model]
pub struct MediaFile {
    pub id: u64,
    pub product_id: Option<u64>,
    pub content_id: Option<u64>,
    pub kind: MediaKind,
    #[serde(skip)]
    pub path: String,
    pub original_name: String,
    pub mime: String,
    pub size_bytes: i64,
    #[default]
    pub is_current: bool,
    pub ai_evidence: Option<Value>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Option<Product>>,
    #[belongs_to]
    pub content: BelongsTo<Option<Content>>,
}

#[factory(MediaFile)]
pub struct MediaFileFactory;

impl MediaFileFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MediaFile> {
        create!(MediaFile {
            content: Content::factory(),
            kind: MediaKind::FinalVideo,
            path: format!("media/2026/{}.mp4", fake.uuid()),
            original_name: "video.mp4",
            mime: "video/mp4",
            size_bytes: 1_000_000,
        })
    }
}
