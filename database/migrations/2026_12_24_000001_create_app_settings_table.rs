use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "
            CREATE TABLE app_settings (
              id smallint PRIMARY KEY DEFAULT 1 CHECK (id = 1),
              weekly_target smallint NOT NULL DEFAULT 3 CHECK (weekly_target BETWEEN 1 AND 21),
              usd_idr_rate integer NOT NULL DEFAULT 18500 CHECK (usd_idr_rate > 0),
              ai_video_enabled boolean NOT NULL DEFAULT false,
              ai_monthly_budget_idr bigint NOT NULL DEFAULT 0 CHECK (ai_monthly_budget_idr >= 0),
              telegram_chat_id text,
              created_at timestamptz NOT NULL DEFAULT now(),
              updated_at timestamptz NOT NULL DEFAULT now(),
              CHECK (NOT ai_video_enabled OR ai_monthly_budget_idr > 0)
            );

            INSERT INTO app_settings DEFAULT VALUES;
        ",
    )
    .unprepared()
    .await?;

    Ok(())
}
