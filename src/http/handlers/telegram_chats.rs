use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::AppSettings;

#[laravel::input]
#[validate(authenticated)]
pub struct ChosenChat {
    #[validate(required, label = "chat")]
    chat_id: String,
}

pub async fn update(Valid(form): Valid<ChosenChat>) -> laravel::Result<Redirect> {
    // A private chat has a positive id. A group's is negative...
    let Some(chat_id) = form.chat_id.parse::<i64>().ok().filter(|id| *id > 0) else {
        invalid!(chat_id => "Chat ini tidak bisa dipakai. Cari chat lagi, lalu pilih dari daftar.");
    };

    update!(AppSettings::query() { telegram_chat_id: chat_id.to_string() }).await?;

    Ok(Redirect::back())
}
