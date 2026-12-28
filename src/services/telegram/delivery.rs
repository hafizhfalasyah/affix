//! The progress of sending one brief. It is short-lived, so it stays in the cache. The messages are stored with
//! it, so every attempt continues the same split even when the product has changed.

use laravel::cache;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::{TelegramError, chosen_chat, saved_chat};
use crate::jobs::SendBrief;

#[derive(Serialize, Deserialize)]
struct Delivery {
    chat_id: String,
    messages: Vec<String>,
    /// How many messages Telegram has accepted.
    sent: usize,
    state: State,
    started_at: Timestamp,
}

#[derive(Serialize, Deserialize)]
enum State {
    Sending,
    Sent,
    Failed(TelegramError),
}

/// What the content page shows. It never holds the chat or the texts.
#[derive(Serialize)]
pub struct DeliveryView {
    status: &'static str,
    sent: usize,
    total: usize,
    message: Option<String>,
    started_at: Timestamp,
}

pub struct NextMessage {
    pub chat_id: String,
    pub text: String,
}

/// Send the messages, or only the rest when the last delivery to the same chat stopped halfway.
pub async fn start(brief_id: u64, messages: Vec<String>) -> laravel::Result<()> {
    let chat_id = chosen_chat().await?;
    // Two tabs must not both find the brief free...
    let started = cache::lock(&format!("{}:start", key(brief_id)), 10.seconds())?
        .get(async || {
            let delivery = match load(brief_id).await? {
                Some(Delivery {
                    state: State::Sending, ..
                }) => return Err(TelegramError::AlreadySending.into()),
                Some(stopped) if matches!(stopped.state, State::Failed(_)) && stopped.chat_id == chat_id => Delivery {
                    state: State::Sending,
                    started_at: laravel::now().timestamp(),
                    ..stopped
                },
                _ => Delivery {
                    chat_id,
                    messages,
                    sent: 0,
                    state: State::Sending,
                    started_at: laravel::now().timestamp(),
                },
            };

            save(brief_id, &delivery).await
        })
        .await?;

    if started.is_none() {
        return Err(TelegramError::AlreadySending.into());
    }

    if let Err(error) = (SendBrief { brief_id }).dispatch().await {
        // Without a job the brief would look busy until the cache forgets it...
        fail(brief_id, TelegramError::Interrupted).await?;

        return Err(error);
    }

    Ok(())
}

/// The first message Telegram has not accepted yet, or `None` when nothing is being sent.
pub async fn next(brief_id: u64) -> laravel::Result<Option<NextMessage>> {
    Ok(sending(brief_id).await?.and_then(|mut delivery| {
        (delivery.sent < delivery.messages.len()).then(|| NextMessage {
            text: delivery.messages.swap_remove(delivery.sent),
            chat_id: delivery.chat_id,
        })
    }))
}

pub async fn advance(brief_id: u64) -> laravel::Result<()> {
    if let Some(mut delivery) = sending(brief_id).await? {
        delivery.sent += 1;

        if delivery.sent == delivery.messages.len() {
            delivery.state = State::Sent;
        }

        save(brief_id, &delivery).await?;
    }

    Ok(())
}

pub async fn fail(brief_id: u64, error: TelegramError) -> laravel::Result<()> {
    if let Some(mut delivery) = sending(brief_id).await? {
        delivery.state = State::Failed(error);
        save(brief_id, &delivery).await?;
    }

    Ok(())
}

/// Stop without a reason, because no page shows a replaced brief's delivery.
pub async fn forget(brief_id: u64) -> laravel::Result<()> {
    cache::forget(&key(brief_id)).await?;

    Ok(())
}

/// The last delivery to the chosen chat. One to an earlier chat says nothing about what is in this one.
pub async fn view(brief_id: u64) -> laravel::Result<Option<DeliveryView>> {
    let Some(delivery) = load(brief_id).await? else {
        return Ok(None);
    };

    if !matches!(delivery.state, State::Sending) && saved_chat().await?.as_ref() != Some(&delivery.chat_id) {
        return Ok(None);
    }

    let (status, message) = match &delivery.state {
        State::Sending => ("sending", None),
        State::Sent => ("sent", None),
        State::Failed(error) => {
            let mut message = format!(
                "Berhenti di pesan {} dari {}. {error}",
                delivery.sent + 1,
                delivery.messages.len()
            );

            if matches!(error, TelegramError::Unclear | TelegramError::Interrupted) {
                message.push_str(" Pesan itu mungkin sudah sampai, jadi bisa muncul dua kali kalau Anda melanjutkan.");
            }

            ("failed", Some(message))
        }
    };

    Ok(Some(DeliveryView {
        status,
        sent: delivery.sent,
        total: delivery.messages.len(),
        message,
        started_at: delivery.started_at,
    }))
}

async fn sending(brief_id: u64) -> laravel::Result<Option<Delivery>> {
    Ok(load(brief_id)
        .await?
        .filter(|delivery| matches!(delivery.state, State::Sending)))
}

async fn load(brief_id: u64) -> laravel::Result<Option<Delivery>> {
    cache::get(&key(brief_id)).await
}

async fn save(brief_id: u64, delivery: &Delivery) -> laravel::Result<()> {
    cache::put(&key(brief_id), delivery, 7.days()).await
}

fn key(brief_id: u64) -> String {
    format!("telegram_delivery:{brief_id}")
}
