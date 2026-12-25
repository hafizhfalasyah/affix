use laravel::validation::InvalidInput;

use crate::domain::ai_requests::AiRequestError;

pub mod ai_request_pastes;
pub mod ai_request_retries;
pub mod ai_tests;
pub mod home;
pub mod product_archives;
pub mod product_photos;
pub mod products;
pub mod sessions;
pub mod settings;

/// Show why an AI request was refused beside the field or button that caused it.
fn beside_field(field: &str, error: laravel::Error) -> laravel::Error {
    match error.downcast_ref::<AiRequestError>() {
        Some(refusal) => {
            let mut errors = InvalidInput::new();
            errors.add(field, refusal.to_string());
            errors.into()
        }
        None => error,
    }
}
