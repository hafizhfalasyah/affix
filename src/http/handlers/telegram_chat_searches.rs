use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::beside_field;
use crate::services::telegram;

pub async fn store() -> laravel::Result<Redirect> {
    let chats = telegram::find_chats()
        .await
        .map_err(|error| beside_field("telegram_search", error.into()))?;
    inertia::flash("telegram_chats", chats)?;

    Ok(Redirect::back())
}
