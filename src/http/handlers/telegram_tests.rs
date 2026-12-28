use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::beside_field;
use crate::services::telegram;

const TEXT: &str = "Pesan uji dari AFFIX. Brief akan dikirim ke chat ini.";

pub async fn store() -> laravel::Result<Redirect> {
    let refused = |error| beside_field("telegram_test", error);
    let chat_id = telegram::chosen_chat().await.map_err(refused)?;

    telegram::send_message(&chat_id, TEXT)
        .await
        .map_err(|error| refused(error.into()))?;
    inertia::flash("notice", "Pesan uji terkirim. Buka Telegram untuk melihatnya.")?;

    Ok(Redirect::back())
}
