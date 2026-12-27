use laravel::prelude::*;

use crate::domain::brief;
use crate::http::handlers::beside_field;
use crate::models::Content;

#[laravel::input]
#[validate(authenticated)]
pub struct HookChoice {
    #[validate(required)]
    version: i16,
    #[validate(required)]
    hook: u8,
}

pub async fn update(content: Content, Valid(form): Valid<HookChoice>) -> laravel::Result<Redirect> {
    brief::choose_hook(content.id, form.version, form.hook)
        .await
        .map_err(|error| beside_field("hook", error))?;

    Ok(Redirect::back())
}
