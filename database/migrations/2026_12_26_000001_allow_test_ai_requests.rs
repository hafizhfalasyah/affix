use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "
            ALTER TABLE ai_requests
              DROP CONSTRAINT ai_requests_purpose_check,
              ADD CONSTRAINT ai_requests_purpose_check CHECK (purpose IN ('ideas','brief','test'));
        ",
    )
    .unprepared()
    .await?;

    Ok(())
}
