//! One test on its own, because the log it reads belongs to the whole process.

use std::io::{self, Write};
use std::sync::{Arc, Mutex, PoisonError};

use app::models::{AppSettings, Brief, User};
use laravel::http::client;
use laravel::model::update;
use laravel::testing::prelude::*;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::format::FmtSpan;

const SECRET: &str = "RAHASIA";
const CHAT: &str = "700112233";

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Log {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap_or_else(PoisonError::into_inner)).into_owned()
    }
}

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend_from_slice(bytes);

        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn with_token() -> Application {
    app::testing::configure()
        .with_env("TELEGRAM_BOT_TOKEN", format!("123:{SECRET}"))
        .create()
}

#[laravel::test(app = with_token)]
async fn the_token_stays_out_of_logs_errors_and_pages(app: Application) -> laravel::Result<()> {
    let log = Log::default();
    let writer = log.clone();
    tracing_subscriber::fmt()
        .with_max_level(LevelFilter::TRACE)
        .with_span_events(FmtSpan::FULL)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .init();
    let owner = User::factory().create().await?;
    update!(AppSettings::query() { telegram_chat_id: CHAT }).await?;

    for answer in [200.into(), 401.into(), 500.into(), client::failed_connection()] {
        let _http = client::fake().with("api.telegram.org/*", answer);
        let brief = Brief::factory().create().await?;
        let content = format!("/contents/{}", brief.content_id);
        let mut bodies = Vec::new();

        for (url, page) in [
            ("/telegram-chat-searches".to_owned(), "/settings"),
            ("/telegram-tests".to_owned(), "/settings"),
            (format!("/briefs/{}/telegram-deliveries", brief.id), content.as_str()),
        ] {
            // The page after the redirect shows the errors, the notice, and the stored failure...
            let page = app.post(url).acting_as(&owner).from(page).follow_redirects().await;

            bodies.push(page.assert_ok().text());
        }

        for body in bodies {
            assert!(!body.contains(SECRET), "a page holds the token");
            assert!(!body.contains(CHAT), "a page holds the chat");
        }
    }

    let log = log.text();
    assert!(log.contains("api.telegram.org"), "the log missed the calls");
    assert!(
        log.contains("to Telegram failed: InvalidToken"),
        "the log missed the failure"
    );
    assert!(!log.contains(SECRET), "the log holds the token");

    Ok(())
}
