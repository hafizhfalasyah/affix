use laravel::model::model;
use laravel::time::Timestamp;

/// The single row that the migration creates.
#[model]
pub struct AppSettings {
    pub id: i16,
    #[default]
    pub weekly_target: i16,
    #[default]
    pub usd_idr_rate: i32,
    #[default]
    pub ai_video_enabled: bool,
    #[default]
    pub ai_monthly_budget_idr: i64,
    #[serde(skip)]
    pub telegram_chat_id: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
