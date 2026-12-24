use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Content, ContentStatus, Mode};

#[model]
pub struct ContentStatusLog {
    pub id: u64,
    pub content_id: u64,
    pub from_status: Option<ContentStatus>,
    pub to_status: ContentStatus,
    pub mode: Option<Mode>,
    pub note: Option<String>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub content: BelongsTo<Content>,
}

#[factory(ContentStatusLog)]
pub struct ContentStatusLogFactory;

impl ContentStatusLogFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<ContentStatusLog> {
        create!(ContentStatusLog {
            content: Content::factory(),
            to_status: ContentStatus::Idea,
        })
    }
}
