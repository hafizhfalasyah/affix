use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "
            CREATE TABLE content_checks (
              content_id bigint NOT NULL REFERENCES contents(id) ON DELETE CASCADE,
              check_key text NOT NULL,
              checked_at timestamptz NOT NULL DEFAULT now(),
              PRIMARY KEY (content_id, check_key)
            );
        ",
    )
    .unprepared()
    .await?;

    Ok(())
}
