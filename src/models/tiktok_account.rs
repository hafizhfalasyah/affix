use laravel::crypt::Encrypted;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, ToSpan};

use crate::models::User;

#[model]
pub struct TiktokAccount {
    pub id: u64,
    pub user_id: u64,
    #[serde(skip)]
    pub open_id: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    #[serde(skip)]
    pub scopes: String,
    #[serde(skip)]
    pub access_token: Encrypted<String>,
    #[serde(skip)]
    pub refresh_token: Encrypted<String>,
    pub access_expires_at: Timestamp,
    pub refresh_expires_at: Timestamp,
    pub last_synced_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(TiktokAccount)]
pub struct TiktokAccountFactory;

impl TiktokAccountFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TiktokAccount> {
        create!(TiktokAccount {
            user: User::factory(),
            open_id: fake.uuid().to_string(),
            display_name: fake.name(),
            scopes: "user.info.basic,video.list",
            access_token: fake.alphanumeric(40),
            refresh_token: fake.alphanumeric(40),
            access_expires_at: laravel::now() + 24.hours(),
            refresh_expires_at: laravel::now() + (365 * 24).hours(),
        })
    }
}
