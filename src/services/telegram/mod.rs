//! Sends messages through the owner's Telegram bot. The bot only sends: it has no webhook and no commands.

pub mod delivery;

use laravel::http::client::{self, Response};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::services::Telegram;
use crate::domain::brief::Section;
use crate::models::AppSettings;

/// The specification keeps a message below 4,096 characters. Telegram counts them in UTF-16 units.
const MAX_UNITS: usize = 4_095;
const MAX_CHATS: usize = 10;
const MAX_NAME: usize = 100;
/// The pause after a 429 that does not name one, in seconds.
const DEFAULT_PAUSE: u64 = 30;

/// Why nothing was sent, in words the owner can act on.
#[derive(Clone, Debug, PartialEq, thiserror::Error, Serialize, Deserialize)]
pub enum TelegramError {
    #[error("Token bot Telegram belum ada. Ikuti langkahnya di Pengaturan.")]
    NoToken,

    #[error("Chat Telegram belum dipilih. Pilih dulu di Pengaturan.")]
    NoChat,

    #[error("Brief ini sedang dikirim. Tunggu sampai selesai.")]
    AlreadySending,

    #[error(
        "Telegram menolak token bot. Salin ulang token dari BotFather ke berkas .env, lalu jalankan ulang laravel dev."
    )]
    InvalidToken,

    #[error(
        "Telegram menolak mengirim ke chat ini. Buka bot Anda di Telegram, tekan Mulai, lalu pilih chatnya lagi di Pengaturan."
    )]
    ChatRefused,

    #[error("Telegram meminta jeda. Coba lagi setelah {retry_after} detik.")]
    Busy { retry_after: u64 },

    #[error("Tidak ada jawaban yang jelas dari Telegram. Periksa sambungan internet, lalu coba lagi.")]
    Unclear,

    #[error("Pengiriman terputus sebelum selesai.")]
    Interrupted,

    #[error("Telegram memberi jawaban yang tidak dikenali. Coba lagi nanti.")]
    Unexpected,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Connection {
    NoToken,
    NoChat,
    Ready,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Chat {
    pub id: String,
    pub name: String,
}

#[derive(Deserialize)]
struct Updates {
    result: Vec<Update>,
}

#[derive(Deserialize)]
struct Update {
    message: Option<Message>,
}

#[derive(Deserialize)]
struct Message {
    chat: Sender,
}

#[derive(Deserialize)]
struct Sender {
    id: i64,
    #[serde(rename = "type")]
    kind: String,
    first_name: Option<String>,
    last_name: Option<String>,
}

pub async fn connection() -> laravel::Result<Connection> {
    Ok(if token().is_err() {
        Connection::NoToken
    } else if saved_chat().await?.is_none() {
        Connection::NoChat
    } else {
        Connection::Ready
    })
}

/// The chat that receives messages, once the connection is complete.
pub async fn chosen_chat() -> laravel::Result<String> {
    token()?;

    Ok(saved_chat().await?.ok_or(TelegramError::NoChat)?)
}

/// Send plain text, so no character of a brief can be read as formatting.
pub async fn send_message(chat_id: &str, text: &str) -> Result<(), TelegramError> {
    call(
        "sendMessage",
        json!({ "chat_id": chat_id, "text": text, "link_preview_options": { "is_disabled": true } }),
    )
    .await?;

    Ok(())
}

/// The people who wrote to the bot in the last day, newest first. Groups are left out, because an unreleased
/// brief must not land in one by mistake.
pub async fn find_chats() -> Result<Vec<Chat>, TelegramError> {
    let updates: Updates = call("getUpdates", json!({}))
        .await?
        .json()
        .map_err(|_| TelegramError::Unexpected)?;
    let mut chats: Vec<Chat> = Vec::new();

    for sender in updates
        .result
        .into_iter()
        .rev()
        .filter_map(|update| Some(update.message?.chat))
    {
        let id = sender.id.to_string();

        if sender.kind == "private" && chats.len() < MAX_CHATS && chats.iter().all(|chat| chat.id != id) {
            let name = [sender.first_name, sender.last_name]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" ");

            chats.push(Chat {
                id,
                name: name.chars().take(MAX_NAME).collect(),
            });
        }
    }

    Ok(chats)
}

/// One message per section. A section that is too long continues in the next message under the same title.
pub fn messages(sections: &[Section]) -> Vec<String> {
    let mut messages = Vec::new();

    for section in sections {
        let title = section.title.to_uppercase();
        let mut heading = title.clone();
        let mut rest = section.body.trim();

        loop {
            let room = MAX_UNITS - units(&heading) - 1;
            let (part, left) = split(rest, room);
            messages.push(format!("{heading}\n{part}"));

            if left.is_empty() {
                break;
            }

            heading = format!("{title} (lanjutan)");
            rest = left;
        }
    }

    messages
}

fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

/// Cut at the last blank line, line, or space that fits, or else in the middle of a word.
fn split(text: &str, room: usize) -> (&str, &str) {
    let mut used = 0;
    let Some((end, _)) = text.char_indices().find(|(_, letter)| {
        used += letter.len_utf16();
        used > room
    }) else {
        return (text, "");
    };
    let cut = ["\n\n", "\n", " "]
        .iter()
        .find_map(|separator| text[..end].rfind(separator))
        .unwrap_or(end);

    (text[..cut].trim_end(), text[cut..].trim_start())
}

fn token() -> Result<String, TelegramError> {
    laravel::config()
        .section::<Telegram>()
        .bot_token
        .clone()
        .filter(|token| !token.is_empty())
        .ok_or(TelegramError::NoToken)
}

async fn saved_chat() -> laravel::Result<Option<String>> {
    Ok(AppSettings::query().first_or_fail().await?.telegram_chat_id)
}

/// The token is part of the URL. The client is told to hide it, and its own error stays inside this function.
async fn call(method: &str, body: Value) -> Result<Response, TelegramError> {
    let response = client::post(format!("https://api.telegram.org/bot{}/{method}", token()?))
        .redact_url()
        .json(body)
        .await
        .map_err(|error| match error {
            client::Error::Connection(_) => TelegramError::Unclear,
            _ => TelegramError::Unexpected,
        })?;

    match response.status().as_u16() {
        200..=299 => Ok(response),
        401 | 404 => Err(TelegramError::InvalidToken),
        400 | 403 => Err(TelegramError::ChatRefused),
        429 => Err(TelegramError::Busy {
            retry_after: response
                .json::<Value>()
                .ok()
                .and_then(|answer| answer["parameters"]["retry_after"].as_u64())
                .unwrap_or(DEFAULT_PAUSE),
        }),
        500..=599 => Err(TelegramError::Unclear),
        _ => Err(TelegramError::Unexpected),
    }
}
