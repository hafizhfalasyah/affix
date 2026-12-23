use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::http::handlers::home;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct SignIn {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Sessions/Create", props! {})
}

pub async fn store(auth: Auth<User>, Valid(input): Valid<SignIn>) -> laravel::Result<Redirect> {
    auth.attempt(&input.email, &input.password)
        .throttle(Limit::per_minute(5))
        .await?;

    Ok(Redirect::intended(home::index, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(redirect!(create))
}
