use laravel::config::database::Source;
use laravel::db::{self, Transaction};
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::stream::TryStreamExt;
use laravel::{Application, storage, task};

/// Keep the owner's keys out of every test. A request to Gemini that no fake answers ends at a closed local
/// port, and without a token nothing is sent to Telegram.
const SERVICES: [(&str, &str); 6] = [
    ("AI_PROVIDER", "gemini"),
    ("GEMINI_API_KEY", "kunci-uji"),
    ("GEMINI_URL", "http://127.0.0.1:9"),
    ("GEMINI_MODEL", "model-utama"),
    ("GEMINI_CHEAPEST_MODEL", "model-hemat"),
    ("TELEGRAM_BOT_TOKEN", ""),
];

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("APP_LOCALE", "id"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .with_envs(SERVICES)
        .refresh_database()
}

/// A second application on this test's own database copy. Unlike the test's connections, which stay
/// in one transaction each, its connections commit and so release their locks.
pub async fn committing_app() -> laravel::Result<Application> {
    let connection = db::default_connection()?;
    let Source::Url(url) = &connection.configuration().source else {
        panic!("the default connection is not a URL");
    };
    let (address, options) = url.split_once('?').unwrap_or((url, ""));
    let (server, _) = address.rsplit_once('/').expect("the URL names a database");
    let database: String = db::query!("SELECT current_database()::text")
        .scalar()
        .await?
        .expect("the connection has a database");

    Ok(crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", format!("{server}/{database}?{options}"))
        .with_envs(SERVICES)
        .create())
}

/// Wait up to five seconds for another connection to need a lock this transaction holds.
pub async fn blocks_another_connection(transaction: &mut Transaction<'_>) -> laravel::Result<bool> {
    for _ in 0..100 {
        let blocks = db::query!(
            transaction,
            "SELECT EXISTS (SELECT 1 FROM pg_locks WHERE NOT granted AND pg_backend_pid() = ANY(pg_blocking_pids(pid)))"
        )
        .scalar::<bool>()
        .await?;

        if blocks == Some(true) {
            return Ok(true);
        }

        task::sleep(50.milliseconds()).await;
    }

    Ok(false)
}

/// Drop a request while it waits for a lock `transaction` holds, then release the lock. Returns the
/// files on the default disk while the request waited, and those left five seconds later at the most.
pub async fn stop_waiting_request(
    request: impl Future,
    mut transaction: Transaction<'_>,
) -> laravel::Result<(Vec<String>, Vec<String>)> {
    let (stopped, waited) = task::join!(
        task::timeout(2.seconds(), request),
        blocks_another_connection(&mut transaction)
    );
    let during = stored_files().await?;

    transaction.rollback().await?;
    assert!(stopped.is_err(), "the request finished before it could be stopped");
    assert!(waited?, "the request never waited for the lock");

    let mut left = stored_files().await?;

    for _ in 0..100 {
        if left.is_empty() {
            break;
        }

        task::sleep(50.milliseconds()).await;
        left = stored_files().await?;
    }

    Ok((during, left))
}

/// Every file on the default disk.
pub async fn stored_files() -> laravel::Result<Vec<String>> {
    storage::all_files("")?.try_collect().await
}
