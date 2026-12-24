use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let owner: Option<User> = request.user().await?;

        Ok(props! {
            if let Some(owner) = owner {
                "owner.name" => owner.name,
            } else {
                owner => inertia::null(),
            }
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
