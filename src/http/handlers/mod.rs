use laravel::validation::InvalidInput;

use crate::domain::ai_requests::AiRequestError;
use crate::domain::brief::BriefError;
use crate::domain::content_status::TransitionError;

pub mod ai_request_pastes;
pub mod ai_request_retries;
pub mod ai_tests;
pub mod brief_hooks;
pub mod brief_requests;
pub mod briefs;
pub mod content_rejections;
pub mod content_selections;
pub mod contents;
pub mod home;
pub mod ideas;
pub mod product_archives;
pub mod product_photos;
pub mod products;
pub mod sessions;
pub mod settings;
pub mod trend_references;

/// Show why the domain refused beside the field or button that caused it.
fn beside_field(field: &str, error: laravel::Error) -> laravel::Error {
    let refusal = error
        .downcast_ref::<AiRequestError>()
        .map(ToString::to_string)
        .or_else(|| error.downcast_ref::<BriefError>().map(ToString::to_string))
        .or_else(|| error.downcast_ref::<TransitionError>().map(ToString::to_string));

    match refusal {
        Some(refusal) => {
            let mut errors = InvalidInput::new();
            errors.add(field, refusal);
            errors.into()
        }
        None => error,
    }
}
