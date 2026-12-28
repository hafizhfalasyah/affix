use app::http::handlers::{contents, ideas};
use app::models::{Content, ContentStatus, ContentStatusLog, MaterialSource, Mode, Product, User};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

async fn select(app: &Application, owner: &User, content: &Content, mode: &str) -> TestResponse {
    app.post(format!("/contents/{}/selection", content.id))
        .acting_as(owner)
        .from(&format!("/contents/{}", content.id))
        .form([("mode", mode)])
        .await
}

async fn reject(app: &Application, owner: &User, content: &Content, reason: &str) -> TestResponse {
    app.post(format!("/contents/{}/rejection", content.id))
        .acting_as(owner)
        .from(&format!("/contents/{}", content.id))
        .form([("reason", reason)])
        .await
}

async fn reopen(app: &Application, owner: &User, content: &Content) -> TestResponse {
    app.delete(format!("/contents/{}/rejection", content.id))
        .acting_as(owner)
        .from(&format!("/contents/{}", content.id))
        .await
}

async fn status(content: &Content) -> laravel::Result<ContentStatus> {
    Ok(Content::find_or_fail(content.id).await?.status)
}

async fn logs(content: &Content) -> laravel::Result<Vec<ContentStatusLog>> {
    content.status_logs().order_by(ContentStatusLog::id.asc()).get().await
}

#[laravel::test]
async fn an_idea_explains_its_score(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = create!(Product::factory() {
        name: "Kemeja flanel",
        price_idr: 99_999,
        commission_percent: "7.25".parse::<Decimal>()?,
        rating: "4.4".parse::<Decimal>()?,
        material_source: MaterialSource::Sample,
    })
    .await?;
    let earlier = create!(Content::factory() { product: &product, title: "Tes kerah" }).await?;
    let idea = create!(Content::factory() { product: &product, similar_to_id: earlier.id }).await?;

    app.get(format!("/contents/{}", idea.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Contents/Show")
        .equals("content.score", 61)
        .equals("delivery", json!(null))
        .equals("content.product_name", "Kemeja flanel")
        .equals("breakdown.visual", 15)
        .equals(
            "basis",
            json!({ "commission_idr": 7_249, "sold_count": null, "rating": "4.4", "material_label": "Sampel" }),
        )
        .equals("similar_to", json!({ "id": earlier.id, "title": "Tes kerah" }))
        .equals(
            "actions",
            json!([
                { "action": "select", "locked_reason": null },
                { "action": "reject", "locked_reason": null },
            ]),
        )
        .equals(
            "mode_options",
            json!([
                { "value": "manual", "label": "Manual", "locked_reason": null },
                { "value": "ai", "label": "AI", "locked_reason": "Mode AI belum diaktifkan." },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn an_idea_is_picked_once_in_manual_mode(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let idea = Content::factory().create().await?;

    select(&app, &owner, &idea, "manual")
        .await
        .assert_redirect_to_route(contents::show, &idea);

    let picked = Content::find_or_fail(idea.id).await?;
    assert_eq!(picked.status, ContentStatus::Selected);
    assert_eq!(picked.mode, Some(Mode::Manual));

    select(&app, &owner, &idea, "manual")
        .await
        .assert_invalid_messages(&[("status", "Aksi ini tidak tersedia untuk konten berstatus Terpilih.")]);
    assert_eq!(logs(&idea).await?.len(), 1);

    // Today's product data no longer explains the kept score...
    app.get(format!("/contents/{}", idea.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("content.mode_label", "Manual")
        .equals("basis", json!(null));

    Ok(())
}

#[laravel::test]
async fn a_refused_pick_changes_nothing(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let idea = Content::factory().create().await?;

    for (mode, message) in [
        ("", "Mode wajib diisi."),
        ("robot", "Pilihan mode tidak valid."),
        ("ai", "Mode AI belum diaktifkan."),
    ] {
        select(&app, &owner, &idea, mode)
            .await
            .assert_invalid_messages(&[("mode", message)]);
    }

    let mut product = Product::find_or_fail(idea.product_id).await?;
    update!(product {
        archived_at: laravel::now()
    })
    .await?;
    select(&app, &owner, &idea, "manual")
        .await
        .assert_invalid_messages(&[("mode", "Produk konten ini sudah diarsipkan.")]);

    assert_eq!(status(&idea).await?, ContentStatus::Idea);
    assert!(logs(&idea).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_rejection_needs_a_reason_and_can_be_undone(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let idea = Content::factory().create().await?;

    for (reason, message) in [
        (String::new(), "Alasan wajib diisi."),
        ("   ".into(), "Alasan wajib diisi."),
        ("a".repeat(1_001), "Alasan maksimal 1000 karakter."),
    ] {
        reject(&app, &owner, &idea, &reason)
            .await
            .assert_invalid_messages(&[("reason", message)]);
    }
    assert_eq!(status(&idea).await?, ContentStatus::Idea);
    assert!(logs(&idea).await?.is_empty());

    reject(&app, &owner, &idea, "Kerah sulit direkam")
        .await
        .assert_redirect_to_route(ideas::index, ());
    assert_eq!(status(&idea).await?, ContentStatus::Rejected);

    reopen(&app, &owner, &idea)
        .await
        .assert_redirect_to_route(contents::show, &idea);
    assert_eq!(status(&idea).await?, ContentStatus::Idea);
    reopen(&app, &owner, &idea).await.assert_invalid(&["status"]);

    let logs = logs(&idea).await?;
    assert_eq!(logs.len(), 2);
    assert_eq!(logs[0].to_status, ContentStatus::Rejected);
    assert_eq!(logs[0].note.as_deref(), Some("Kerah sulit direkam"));
    assert_eq!(logs[1].to_status, ContentStatus::Idea);

    Ok(())
}

#[laravel::test]
async fn the_board_groups_contents_by_status(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = create!(Product::factory() { name: "Kemeja flanel" }).await?;
    let at = |text: &str| text.parse::<Timestamp>().expect("the test time is valid");

    for status in [ContentStatus::Idea, ContentStatus::Rejected] {
        create!(Content::factory() { product: &product, status }).await?;
    }
    for number in 1..=11 {
        create!(Content::factory() {
            product: &product,
            title: format!("Terpilih {number}"),
            status: ContentStatus::Selected,
            mode: Mode::Manual,
            updated_at: at("2026-12-01T00:00:00Z").plus(number.hours()),
        })
        .await?;
    }
    for (title, planned_at) in [("Nanti", "2026-12-31T12:00:00Z"), ("Dulu", "2026-12-29T12:00:00Z")] {
        create!(Content::factory() {
            product: &product,
            title,
            status: ContentStatus::Scheduled,
            mode: Mode::Manual,
            planned_at: at(planned_at),
        })
        .await?;
    }

    let board = app.get("/contents").acting_as(&owner).await;
    let page = board.assert_ok().assert_inertia();
    page.component("Contents/Index")
        .equals("contents", json!(null))
        .has_count("groups", 8)
        .equals("groups.0.count", 11)
        .has_count("groups.0.contents", 10)
        .equals("groups.0.contents.0.title", "Terpilih 11")
        .equals("groups.0.contents.0.product_name", "Kemeja flanel")
        .equals("groups.4.contents.0.title", "Dulu")
        .equals("groups.4.contents.0.planned_at", "2026-12-29T12:00:00Z")
        .equals("groups.4.contents.1.title", "Nanti");

    for (index, label) in [
        "Terpilih",
        "Brief siap",
        "Produksi",
        "Review",
        "Terjadwal",
        "Tayang",
        "Dievaluasi",
        "Diarsipkan",
    ]
    .iter()
    .enumerate()
    {
        page.equals(&format!("groups.{index}.label"), label);
    }

    app.get("/contents?status=selected&mode=manual&page=1")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("groups", json!([]))
        .equals("status_label", "Terpilih")
        .equals("contents.total", 11)
        .has_count("contents.data", 11);

    Ok(())
}

#[laravel::test]
async fn the_board_filters_by_mode_and_product(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let shirt = create!(Product::factory() { name: "Kemeja" }).await?;
    let trousers = create!(Product::factory() { name: "Celana" }).await?;

    for (product, mode, title) in [
        (&shirt, Mode::Manual, "Kemeja manual"),
        (&shirt, Mode::Ai, "Kemeja AI"),
        (&trousers, Mode::Manual, "Celana manual"),
    ] {
        create!(Content::factory() { product, mode, title, status: ContentStatus::Selected }).await?;
    }

    for (query, count) in [
        (String::new(), 3),
        ("mode=ai".into(), 1),
        (format!("product={}", shirt.id), 2),
        (format!("product={}&mode=manual", shirt.id), 1),
        // A filter that means nothing is left out...
        ("status=idea&mode=robot&product=999999".into(), 3),
        ("status=apa&product=kemeja".into(), 3),
    ] {
        app.get(format!("/contents?{query}"))
            .acting_as(&owner)
            .await
            .assert_ok()
            .assert_inertia()
            .has_count("groups", 8)
            .equals("groups.0.count", count);
    }

    app.get(format!("/contents?product={}&mode=manual", shirt.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("groups.0.contents.0.title", "Kemeja manual")
        .equals("product", json!({ "id": shirt.id, "name": "Kemeja" }))
        .equals("mode", "manual");

    Ok(())
}
