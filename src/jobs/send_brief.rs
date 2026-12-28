use std::time::Duration;

use laravel::queue::{Attempt, Queueable, job};

use crate::models::Brief;
use crate::services::telegram::{self, TelegramError, delivery};

/// The last attempt, as in `#[job]`, which takes only a literal.
const TRIES: u32 = 4;
/// A longer pause than this is the owner's to wait out, in seconds.
const MAX_PAUSE: u64 = 300;

/// Send the remaining messages of one brief in order.
#[derive(Queueable)]
pub struct SendBrief {
    pub brief_id: u64,
}

// Only a 429 says that the message did not arrive, so only that runs the job again. After any other error the
// message may be there already, and Telegram cannot recognize a repeated one...
#[job(tries = 4, max_errors = 1, timeout = 5.minutes())]
impl SendBrief {
    pub async fn handle(self, attempt: &Attempt) -> laravel::Result<()> {
        while let Some(next) = delivery::next(self.brief_id).await? {
            // The rest of a replaced brief would mix with the new version in the chat...
            if !is_active(self.brief_id).await? {
                return delivery::forget(self.brief_id).await;
            }

            match telegram::send_message(&next.chat_id, &next.text).await {
                Ok(()) => delivery::advance(self.brief_id).await?,
                Err(TelegramError::Busy { retry_after }) if attempt.number() < TRIES && retry_after <= MAX_PAUSE => {
                    attempt.release(Duration::from_secs(retry_after));

                    return Ok(());
                }
                Err(error) => {
                    laravel::report(laravel::Error::msg(format!(
                        "Sending brief {} to Telegram failed: {error:?}",
                        self.brief_id
                    )));

                    return delivery::fail(self.brief_id, error).await;
                }
            }
        }

        Ok(())
    }

    async fn failed(self, _error: &laravel::Error) -> laravel::Result<()> {
        delivery::fail(self.brief_id, TelegramError::Interrupted).await
    }
}

async fn is_active(brief_id: u64) -> laravel::Result<bool> {
    Ok(Brief::find(brief_id).await?.is_some_and(|brief| brief.is_active))
}
