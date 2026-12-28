use laravel::time::Timestamp;
use laravel::time::civil::DateTime;
use laravel::validation::InvalidInput;

use crate::domain::ai_requests::AiRequestError;
use crate::domain::brief::BriefError;
use crate::domain::content_status::TransitionError;
use crate::services::telegram::TelegramError;

pub mod ai_request_pastes;
pub mod ai_request_retries;
pub mod ai_tests;
pub mod brief_hooks;
pub mod brief_requests;
pub mod briefs;
pub mod calendar;
pub mod content_archives;
pub mod content_checks;
pub mod content_modes;
pub mod content_productions;
pub mod content_publications;
pub mod content_rejections;
pub mod content_reviews;
pub mod content_revisions;
pub mod content_schedule_cancellations;
pub mod content_schedules;
pub mod content_selections;
pub mod contents;
pub mod final_videos;
pub mod home;
pub mod ideas;
pub mod product_archives;
pub mod product_photos;
pub mod products;
pub mod sessions;
pub mod settings;
pub mod telegram_chat_searches;
pub mod telegram_chats;
pub mod telegram_deliveries;
pub mod telegram_tests;
pub mod trend_references;

/// Show why the domain refused beside the field or button that caused it. An action the status no longer
/// allows goes to `status`, because its form is gone once the page shows the new status.
fn beside_field(field: &str, error: laravel::Error) -> laravel::Error {
    let field = match error.downcast_ref() {
        Some(TransitionError::NotAllowed { .. }) => "status",
        _ => field,
    };
    let refusal = error
        .downcast_ref::<AiRequestError>()
        .map(ToString::to_string)
        .or_else(|| error.downcast_ref::<BriefError>().map(ToString::to_string))
        .or_else(|| error.downcast_ref::<TransitionError>().map(ToString::to_string))
        .or_else(|| error.downcast_ref::<TelegramError>().map(ToString::to_string));

    match refusal {
        Some(refusal) => {
            let mut errors = InvalidInput::new();
            errors.add(field, refusal);
            errors.into()
        }
        None => error,
    }
}

/// Read the value of a `datetime-local` input, which the owner fills in WIB.
fn wib_time(field: &str, text: &str) -> laravel::Result<Timestamp> {
    let time = DateTime::strptime("%Y-%m-%dT%H:%M", text).and_then(|time| time.in_tz("Asia/Jakarta"));

    match time {
        Ok(time) => Ok(time.timestamp()),
        Err(_) => {
            let mut errors = InvalidInput::new();
            errors.add(field, "Waktu ini tidak bisa dipakai. Pilih tanggal lain.");
            Err(errors.into())
        }
    }
}
