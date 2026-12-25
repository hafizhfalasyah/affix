use laravel::config::database::Source;
use laravel::db::{self, Transaction};
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::{Application, task};

/// Keep the owner's key out of every test. A request that no fake answers ends at a closed local port.
const AI: [(&str, &str); 5] = [
    ("AI_PROVIDER", "gemini"),
    ("GEMINI_API_KEY", "kunci-uji"),
    ("GEMINI_URL", "http://127.0.0.1:9"),
    ("GEMINI_MODEL", "model-utama"),
    ("GEMINI_CHEAPEST_MODEL", "model-hemat"),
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
        .with_envs(AI)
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
        .with_envs(AI)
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
