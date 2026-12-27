use app::domain::{ai_requests, ideas};
use app::http::handlers::ideas as idea_handlers;
use app::jobs::RunAiRequest;
use app::models::{
    AiFailure, AiPurpose, AiRequest, AiRequestStatus, Content, ContentStatus, MaterialSource, Product, User,
};
use app::testing::{blocks_another_connection, committing_app};
use laravel::db;
use laravel::model::{create, update};
use laravel::queue;
use laravel::task;
use laravel::testing::prelude::*;
use serde_json::Value;

/// Five ideas, each pointing to the given content as similar.
fn answer(similar_to_ids: [Option<u64>; 5]) -> Value {
    let ideas: Vec<Value> = similar_to_ids
        .into_iter()
        .enumerate()
        .map(|(index, similar_to_id)| {
            json!({
                "title": format!("Ide {index}"),
                "angle": "Kerah ditarik dan dicuci",
                "objective": "sales",
                "format": "product_test",
                "hook_type": "demonstration",
                "rationale": "Pembeli ragu pada kerah",
                "visual_score": 20,
                "visual_reason": "Tarikan mudah terlihat",
                "similar_to_id": similar_to_id,
            })
        })
        .collect();

    json!({ "ideas": ideas })
}

/// A product with a commission of Rp10.000 per order.
async fn product() -> laravel::Result<Product> {
    create!(Product::factory() {
        price_idr: 100_000,
        commission_percent: laravel::numeric::Decimal::from(10),
        sold_count: 100,
        material_source: MaterialSource::Sample,
    })
    .await
}

async fn pending(product: &Product, prompt: impl Into<String>) -> laravel::Result<AiRequest> {
    create!(AiRequest::factory() { product, prompt: prompt.into() }).await
}

async fn contents_of(product: &Product) -> laravel::Result<Vec<Content>> {
    product.contents().order_by(Content::id.asc()).get().await
}

#[laravel::test]
async fn an_answer_becomes_five_scored_ideas_once(_app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let request = pending(&product, "data produk").await?;

    ai_requests::succeed(&request, answer([None; 5]), 1, 1).await?;
    // A pasted answer and a repeated job may both arrive after it...
    ai_requests::succeed(&request, answer([None; 5]), 1, 1).await?;
    assert!(
        ai_requests::paste(&request, &answer([None; 5]).to_string())
            .await
            .is_err()
    );

    let ideas = contents_of(&product).await?;
    assert_eq!(ideas.len(), 5);
    for idea in ideas {
        assert_eq!(idea.status, ContentStatus::Idea);
        assert_eq!(idea.mode, None);
        assert_eq!(idea.score, 18 + 10 + 25 + 20);
        assert_eq!(idea.score_breakdown.commission, 18);
        assert_eq!(idea.score_breakdown.demand, 10);
        assert_eq!(idea.score_breakdown.material, 25);
        assert_eq!(idea.score_breakdown.visual, 20);
        assert_eq!(idea.score_breakdown.visual_reason, "Tarikan mudah terlihat");
    }

    Ok(())
}

#[laravel::test]
async fn a_pasted_answer_becomes_ideas_too(_app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let request = pending(&product, "data produk").await?;

    ai_requests::paste(&request, &answer([None; 5]).to_string()).await?;

    assert_eq!(contents_of(&product).await?.len(), 5);

    Ok(())
}

#[laravel::test]
async fn only_a_content_named_in_the_prompt_counts_as_similar(_app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let known = create!(Content::factory() { product: &product }).await?;
    let unnamed = create!(Content::factory() { product: &product }).await?;
    let foreign = Content::factory().create().await?;
    let prompt = json!({ "konten_sebelumnya": [{ "id": known.id }] }).to_string();
    let answer = answer([Some(known.id), Some(unnamed.id), Some(foreign.id), Some(u64::MAX), None]);

    for (prompt, expected) in [
        (prompt.as_str(), [Some(known.id), None, None, None, None]),
        ("bukan JSON", [None; 5]),
        ("{}", [None; 5]),
    ] {
        let request = pending(&product, prompt).await?;
        let before = contents_of(&product).await?.len();

        ai_requests::succeed(&request, answer.clone(), 1, 1).await?;

        let similar: Vec<_> = contents_of(&product)
            .await?
            .iter()
            .skip(before)
            .map(|idea| idea.similar_to_id)
            .collect();
        assert_eq!(similar, expected, "for the prompt {prompt}");
    }

    Ok(())
}

#[laravel::test]
async fn an_idea_that_cannot_be_stored_leaves_the_request_unanswered(_app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let request = pending(&product, "data produk").await?;
    // The database refuses a score above 100, here on the last idea only...
    let mut broken = answer([None; 5]);
    broken["ideas"][4]["visual_score"] = json!(90);

    assert!(ai_requests::succeed(&request, broken, 1, 1).await.is_err());

    let request = AiRequest::find_or_fail(request.id).await?;
    assert_eq!(request.status, AiRequestStatus::Pending);
    assert_eq!(request.response, None);
    assert!(contents_of(&product).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn an_answer_during_a_product_save_uses_the_new_data(_app: Application) -> laravel::Result<()> {
    committing_app()
        .await?
        .scope(async || {
            let product = product().await?;
            let request = pending(&product, "data produk").await?;
            let mut save = db::begin().await?;
            let saved = save
                .scope(async |_| {
                    let mut product = Product::find_locked(product.id).await?;
                    update!(product { sold_count: 10_000 }).await?;

                    ideas::rescore(&product).await
                })
                .await;

            let (answered, waited) = task::join!(ai_requests::succeed(&request, answer([None; 5]), 1, 1), async {
                let waited = blocks_another_connection(&mut save).await;

                save.commit().await.and(waited)
            });

            let stored = contents_of(&product).await;

            // Nothing rolls these rows back, and deleting the product deletes its requests...
            product.contents().delete().await?;
            product.delete().await?;

            saved?;
            answered?;
            assert!(waited?, "the answer never waited for the save");
            let demand: Vec<_> = stored?.iter().map(|idea| idea.score_breakdown.demand).collect();
            assert_eq!(demand, [25; 5]);

            Ok(())
        })
        .await
}

#[laravel::test]
async fn the_owner_asks_for_ideas(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let queue = queue::fake();
    let product = create!(Product::factory() { name: "Kemeja flanel" }).await?;
    let ask = async || {
        app.post("/ideas")
            .acting_as(&owner)
            .from("/ideas")
            .form([("product_id", product.id)])
            .await
    };

    ask().await.assert_redirect_to(format!("/ideas?product={}", product.id));

    let request = AiRequest::query().first_or_fail().await?;
    assert_eq!(request.purpose, AiPurpose::Ideas);
    assert_eq!(request.product_id, Some(product.id));
    assert!(request.prompt.contains("Kemeja flanel"));

    ask().await.assert_invalid_messages(&[(
        "product_id",
        "Permintaan yang sama masih berjalan. Tunggu sampai selesai.",
    )]);
    queue.assert_pushed_times::<RunAiRequest>(1);

    app.get(format!("/ideas?product={}", product.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Ideas/Index")
        .equals("product.id", product.id)
        .equals("ai_request.status", "pending")
        .equals("ai_request_product.name", "Kemeja flanel")
        .missing("ai_request.prompt")
        .missing("ai_request.response");

    Ok(())
}

#[laravel::test]
async fn ideas_need_an_active_product(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let queue = queue::fake();
    let archived = create!(Product::factory() { archived_at: laravel::now() }).await?;

    for (product_id, message) in [
        (String::new(), "Produk wajib diisi."),
        (archived.id.to_string(), "Pilihan produk tidak valid."),
        ("999999".into(), "Pilihan produk tidak valid."),
    ] {
        app.post("/ideas")
            .acting_as(&owner)
            .from("/ideas")
            .form([("product_id", product_id)])
            .await
            .assert_invalid_messages(&[("product_id", message)]);
    }

    queue.assert_nothing_pushed();
    app.assert_database_empty("ai_requests").await;

    Ok(())
}

#[laravel::test]
async fn the_list_is_sorted_by_score_and_split_by_status(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let low = create!(Content::factory() { product: &product, title: "rendah", score: 40 }).await?;
    create!(Content::factory() { product: &product, title: "lama", score: 80 }).await?;
    create!(Content::factory() { product: &product, title: "baru", score: 80, similar_to_id: low.id }).await?;
    create!(Content::factory() { product: &product, title: "ditolak", status: ContentStatus::Rejected }).await?;
    create!(Content::factory() {
        product: &product,
        status: ContentStatus::Selected,
        mode: app::models::Mode::Manual,
    })
    .await?;
    create!(Content::factory() { title: "produk lain", score: 90 }).await?;
    let titles = async |url: String| -> Vec<String> {
        let mut titles = Vec::new();
        app.get(&url)
            .acting_as(&owner)
            .await
            .assert_ok()
            .assert_inertia()
            .satisfies("ideas.data", |ideas: Vec<Value>| {
                titles = ideas
                    .iter()
                    .filter_map(|idea| idea["title"].as_str().map(str::to_owned))
                    .collect();
                true
            });
        titles
    };

    assert_eq!(titles("/ideas".into()).await, ["produk lain", "baru", "lama", "rendah"]);
    assert_eq!(titles("/ideas?product=salah".into()).await.len(), 4);
    assert_eq!(
        titles(format!("/ideas?product={}", product.id)).await,
        ["baru", "lama", "rendah"]
    );
    assert_eq!(
        titles(format!("/ideas?product={}&rejected=true", product.id)).await,
        ["ditolak"]
    );
    app.get(format!("/ideas?product={}", product.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("ideas.data.0.similar_title", "rendah")
        .equals("ideas.data.1.similar_title", json!(null));

    Ok(())
}

#[laravel::test]
async fn an_archived_product_hides_its_ideas_and_requests(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let archived = create!(Product::factory() { archived_at: laravel::now() }).await?;
    create!(Content::factory() { product: &archived }).await?;
    pending(&archived, "data produk").await?;

    app.get("/ideas")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("ideas.data", 0)
        .has_count("product_options", 0)
        .equals("ai_request", json!(null));
    for id in [archived.id, 999_999] {
        app.get(format!("/ideas?product={id}"))
            .acting_as(&owner)
            .await
            .assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn a_failed_request_offers_a_retry_and_a_paste(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let queue = queue::fake();
    let failed = create!(AiRequest::factory() {
        status: AiRequestStatus::Failed,
        error: AiFailure::Timeout,
    })
    .await?;

    app.get("/ideas")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("ai_request.message", AiFailure::Timeout.message())
        .equals("ai_request.can_retry", true)
        .satisfies("ai_request.copy_text", |text: String| text.contains(&failed.prompt));

    app.post(format!("/ai-requests/{}/retry", failed.id))
        .acting_as(&owner)
        .from("/ideas")
        .await
        .assert_redirect_to_route(idea_handlers::index, ());
    queue.assert_pushed_times::<RunAiRequest>(1);

    let paste = async |answer: &str| {
        app.post(format!("/ai-requests/{}/paste", failed.id))
            .acting_as(&owner)
            .from("/ideas")
            .form([("answer", answer)])
            .await
    };
    paste("")
        .await
        .assert_invalid_messages(&[("answer", "Jawaban AI wajib diisi.")]);
    paste(&"a".repeat(50_001))
        .await
        .assert_invalid_messages(&[("answer", "Jawaban AI maksimal 50000 karakter.")]);
    paste("bukan JSON").await.assert_invalid(&["answer"]);
    app.assert_database_empty("contents").await;

    paste(&answer([None; 5]).to_string())
        .await
        .assert_redirect_to_route(idea_handlers::index, ());
    app.get("/ideas")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("ideas.data", 5);

    Ok(())
}

#[laravel::test]
async fn an_exhausted_quota_offers_only_a_paste(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let exhausted = create!(AiRequest::factory() {
        status: AiRequestStatus::Failed,
        error: AiFailure::Quota,
    })
    .await?;

    app.get("/ideas")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("ai_request.can_retry", false)
        .has("ai_request.copy_text");
    app.post(format!("/ai-requests/{}/retry", exhausted.id))
        .acting_as(&owner)
        .from("/ideas")
        .await
        .assert_invalid_messages(&[("ai_request", "Permintaan ini tidak bisa diulang.")]);

    Ok(())
}
