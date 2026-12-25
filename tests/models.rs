use app::models::{
    AiFailure, AiPurpose, AiRequest, AiRequestStatus, Brief, BriefSource, Content, ContentFormat, ContentStatus,
    ContentStatusLog, Cost, CostKind, Diagnosis, Evaluation, HookType, MaterialSource, MediaFile, MediaKind,
    MetricSnapshot, MetricSource, Mode, Objective, PerformanceInput, Product, ProductFacts, TiktokAccount,
    TrendReference, User, Verdict,
};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

/// Store every variant, so the Rust names cannot drift from the database's `CHECK` lists.
macro_rules! assert_every_variant_is_stored {
    ($($model:ident.$column:ident: $enumeration:ident),+ $(,)?) => {
        $(
            for variant in $enumeration::VARIANTS {
                let model = create!($model::factory() { $column: variant }).await?;

                assert_eq!($model::find_or_fail(model.id).await?.$column, *variant);
            }
        )+
    };
}

#[laravel::test]
async fn every_enum_variant_is_stored(_app: Application) -> laravel::Result<()> {
    assert_every_variant_is_stored!(
        Content.objective: Objective,
        Content.format: ContentFormat,
        Content.hook_type: HookType,
        ContentStatusLog.to_status: ContentStatus,
        Brief.mode: Mode,
        Brief.source: BriefSource,
        AiRequest.purpose: AiPurpose,
        AiRequest.status: AiRequestStatus,
        MetricSnapshot.source: MetricSource,
        Cost.kind: CostKind,
        Evaluation.diagnosis: Diagnosis,
        Evaluation.verdict: Verdict,
    );

    for mode in Mode::VARIANTS {
        let content = create!(Content::factory() { mode }).await?;

        assert_eq!(Content::find_or_fail(content.id).await?.mode, Some(*mode));
    }

    for source in MaterialSource::VARIANTS {
        let product = create!(Product::factory() { material_source: source, permission_note: "Ada izin" }).await?;

        assert_eq!(Product::find_or_fail(product.id).await?.material_source, *source);
    }

    for error in AiFailure::VARIANTS {
        let request = create!(AiRequest::factory() { error }).await?;

        assert_eq!(AiRequest::find_or_fail(request.id).await?.error, Some(*error));
    }

    for kind in MediaKind::VARIANTS {
        let file = create!(MediaFile::factory() { kind, ai_evidence: json!({ "tool": "contoh" }) }).await?;

        assert_eq!(MediaFile::find_or_fail(file.id).await?.kind, *kind);
    }

    Ok(())
}

#[laravel::test]
async fn status_labels_follow_the_specification(_app: Application) {
    let labels: Vec<_> = ContentStatus::VARIANTS.iter().map(|status| status.label()).collect();

    assert_eq!(
        labels,
        [
            "Ide",
            "Ditolak",
            "Terpilih",
            "Brief siap",
            "Produksi",
            "Review",
            "Terjadwal",
            "Tayang",
            "Dievaluasi",
            "Diarsipkan"
        ]
    );
}

#[laravel::test]
async fn tiktok_tokens_are_encrypted_and_never_serialized(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(TiktokAccount::factory() {
        user: &user,
        open_id: "open-id-rahasia",
        access_token: "akses-rahasia",
        refresh_token: "segar-rahasia",
    })
    .await?;

    let stored: String = db::query!("SELECT access_token || refresh_token FROM tiktok_accounts")
        .scalar()
        .await?
        .expect("the account is stored");
    let account = TiktokAccount::find_or_fail(account.id).await?;

    assert!(!stored.contains("rahasia"));
    assert_eq!(account.access_token.as_str(), "akses-rahasia");
    assert_eq!(account.refresh_token.as_str(), "segar-rahasia");
    assert!(!serde_json::to_string(&account)?.contains("rahasia"));
    assert!(!format!("{account:?}").contains("akses-rahasia"));

    Ok(())
}

#[laravel::test]
async fn product_facts_default_to_empty_lists(_app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;

    assert_eq!(product.facts, ProductFacts::default());

    db::query!("UPDATE products SET facts = '{{\"colors\": [\"Hitam\"]}}'")
        .update()
        .await?;

    let facts = Product::find_or_fail(product.id).await?.facts;

    assert_eq!(facts.colors, ["Hitam"]);
    assert!(facts.sizes.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_content_loads_everything_recorded_about_it(_app: Application) -> laravel::Result<()> {
    let content = Content::factory()
        .has(Content::status_logs, ContentStatusLog::factory())
        .has(Content::briefs, Brief::factory())
        .has(Content::media_files, MediaFile::factory())
        .has(Content::ai_requests, AiRequest::factory())
        .has(Content::metric_snapshots, MetricSnapshot::factory())
        .has(Content::performance_inputs, PerformanceInput::factory())
        .has(Content::costs, Cost::factory())
        .has(Content::evaluation, Evaluation::factory())
        .create()
        .await?;
    let similar = create!(Content::factory() { similar_to: &content }).await?;

    let content = Content::query()
        .filter(Content::id.eq(content.id))
        .with(Content::product)
        .with((
            Content::status_logs,
            Content::briefs,
            Content::media_files,
            Content::ai_requests,
            Content::metric_snapshots,
            Content::performance_inputs,
            Content::costs,
            Content::evaluation,
        ))
        .first_or_fail()
        .await?;

    assert_eq!(content.product.id, content.product_id);
    assert_eq!(content.status_logs.len(), 1);
    assert_eq!(content.briefs.len(), 1);
    assert_eq!(content.media_files.len(), 1);
    assert_eq!(content.ai_requests.len(), 1);
    assert_eq!(content.metric_snapshots.len(), 1);
    assert_eq!(content.performance_inputs.len(), 1);
    assert_eq!(content.costs.len(), 1);
    assert!(content.evaluation.is_some());
    assert_eq!(similar.similar_to_id, Some(content.id));

    Ok(())
}

#[laravel::test]
async fn a_product_loads_its_references_and_contents(_app: Application) -> laravel::Result<()> {
    let product = Product::factory()
        .has(Product::trend_references, TrendReference::factory().count(2))
        .has(Product::contents, Content::factory().count(3))
        .create()
        .await?;

    let product = Product::query()
        .filter(Product::id.eq(product.id))
        .with((Product::trend_references, Product::contents))
        .first_or_fail()
        .await?;

    assert_eq!(product.trend_references.len(), 2);
    assert_eq!(product.contents.len(), 3);

    Ok(())
}
