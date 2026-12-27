use app::domain::purchase_cost;
use app::http::handlers::products;
use app::models::{Content, ContentStatus, Cost, CostKind, MaterialSource, MediaFile, MediaKind, Mode, Product, User};
use app::testing::{blocks_another_connection, committing_app};
use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::storage;
use laravel::task;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil::Date};
use serde_json::Value;

/// 24 December in UTC, already 25 December in WIB.
const LATE_EVENING: &str = "2026-12-24T18:00:00Z";
const LINK: &str = "https://example.com/produk/kemeja";

/// A complete form, with the given fields changed.
fn form(changes: Value) -> Value {
    let mut form = json!({
        "name": "Kemeja contoh",
        "category": "Kemeja",
        "url": LINK,
        "shop_name": "Toko Contoh",
        "price_idr": "99999",
        "commission_percent": "7.25",
        "rating": "4.8",
        "sold_count": "1200",
        "facts": {
            "colors": ["Hitam", "Putih"],
            "materials": ["Katun"],
            "sizes": [],
            "features": [],
            "size_chart": "",
        },
        "buyer_notes": "",
        "material_source": "none",
        "permission_note": "",
        "purchase_price_idr": "",
    });

    for (field, value) in changes.as_object().expect("the changes are an object") {
        form[field] = value.clone();
    }

    form
}

async fn create_product(app: &Application, owner: &User, changes: Value) -> TestResponse {
    app.post("/products").acting_as(owner).json(form(changes)).await
}

async fn update_product(app: &Application, owner: &User, product: &Product, changes: Value) -> TestResponse {
    app.put(format!("/products/{}", product.id))
        .acting_as(owner)
        .json(form(changes))
        .await
}

#[laravel::test]
async fn commission_per_order_rounds_down(_app: Application) -> laravel::Result<()> {
    for (price_idr, percent, expected) in [
        (99_999, "7.25", 7_249),
        (100_000, "7.25", 7_250),
        (99_999, "0", 0),
        (99_999, "100", 99_999),
    ] {
        let product = create!(Product::factory() {
            price_idr,
            commission_percent: percent.parse::<Decimal>()?,
        })
        .await?;

        assert_eq!(product.commission_per_order(), expected, "{price_idr} at {percent}%");
    }

    Ok(())
}

#[laravel::test]
async fn a_purchase_is_recorded_once_and_keeps_its_date(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    let other = Product::factory().create().await?;

    app.travel_to(LATE_EVENING.parse::<Timestamp>()?);
    purchase_cost::record(product.id, 85_000).await?;
    purchase_cost::record(other.id, 40_000).await?;
    app.travel(3.days());
    purchase_cost::record(product.id, 90_000).await?;

    let costs = Cost::query().filter(Cost::product_id.eq(product.id)).get().await?;

    assert_eq!(costs.len(), 1);
    assert_eq!(costs[0].kind, CostKind::ProductPurchase);
    assert_eq!(costs[0].amount_idr, 90_000);
    assert_eq!(costs[0].incurred_on, "2026-12-25".parse::<Date>()?);
    assert_eq!(
        purchase_cost::find(other.id).await?.map(|cost| cost.amount_idr),
        Some(40_000)
    );

    Ok(())
}

#[laravel::test]
async fn two_saves_at_once_record_one_purchase(_app: Application) -> laravel::Result<()> {
    committing_app()
        .await?
        .scope(async || {
            let product = Product::factory().create().await?;
            let mut first = db::begin().await?;
            let recorded = first
                .scope(async |_| purchase_cost::record(product.id, 85_000).await)
                .await;

            let (second, waited) = task::join!(purchase_cost::record(product.id, 90_000), async {
                let waited = blocks_another_connection(&mut first).await;

                first.commit().await.and(waited)
            });

            let costs = Cost::query().filter(Cost::product_id.eq(product.id)).get().await;

            // Nothing rolls these rows back, so delete them before anything can fail the test.
            Cost::query().filter(Cost::product_id.eq(product.id)).delete().await?;
            product.delete().await?;

            recorded?;
            second?;
            assert!(waited?, "the second save never waited for the first");

            let amounts: Vec<_> = costs?.iter().map(|cost| cost.amount_idr).collect();
            assert_eq!(amounts, [90_000]);

            Ok(())
        })
        .await
}

#[laravel::test]
async fn the_owner_adds_a_product(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    let response = create_product(&app, &owner, json!({})).await;

    let product = Product::query().first_or_fail().await?;
    response.assert_redirect_to_route(products::edit, &product);
    assert_eq!(product.name, "Kemeja contoh");
    assert_eq!(product.commission_percent, "7.25".parse::<Decimal>()?);
    assert_eq!(product.facts.colors, ["Hitam", "Putih"]);
    assert_eq!(product.facts.size_chart, None);
    assert_eq!(product.material_source, MaterialSource::None);
    app.assert_database_empty("costs").await;

    app.get(format!("/products/{}/edit", product.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Products/Edit")
        .equals("product.name", "Kemeja contoh")
        .equals("purchase_price_idr", json!(null))
        .equals("has_contents", false)
        .has_count("photos", 0)
        .has_count("material_options", 4);

    Ok(())
}

#[laravel::test]
async fn saving_a_purchased_product_again_keeps_one_cost(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let purchased = |price: &str| json!({ "material_source": "purchased", "purchase_price_idr": price });

    app.travel_to(LATE_EVENING.parse::<Timestamp>()?);
    create_product(&app, &owner, purchased("85000")).await.assert_redirect();
    let product = Product::query().first_or_fail().await?;
    app.travel(3.days());

    for (changes, amount_idr) in [
        (purchased("85000"), 85_000),
        (purchased("90000"), 90_000),
        (
            json!({ "material_source": "sample", "purchase_price_idr": "1" }),
            90_000,
        ),
        (purchased("70000"), 70_000),
    ] {
        update_product(&app, &owner, &product, changes).await.assert_redirect();

        let costs = Cost::query().get().await?;

        assert_eq!(costs.len(), 1);
        assert_eq!(costs[0].product_id, Some(product.id));
        assert_eq!(costs[0].amount_idr, amount_idr);
        assert_eq!(costs[0].incurred_on, "2026-12-25".parse::<Date>()?);
    }

    Ok(())
}

#[laravel::test]
async fn a_refused_form_writes_nothing(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    create_product(
        &app,
        &owner,
        json!({ "name": "", "material_source": "purchased", "purchase_price_idr": "85000" }),
    )
    .await
    .assert_invalid(&["name"]);

    app.assert_database_empty("products").await;
    app.assert_database_empty("costs").await;

    Ok(())
}

#[laravel::test]
async fn each_wrong_field_is_explained_in_indonesian(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    create!(Product::factory() { url: "https://example.com/sudah-ada" }).await?;

    for (changes, field, message) in [
        (json!({ "name": "" }), "name", "Nama wajib diisi."),
        (
            json!({ "category": "a".repeat(61) }),
            "category",
            "Kategori maksimal 60 karakter.",
        ),
        (
            json!({ "url": "http://example.com/a" }),
            "url",
            "Tautan harus diawali https://.",
        ),
        (
            json!({ "url": "https://example.com/sudah-ada" }),
            "url",
            "Tautan sudah dipakai.",
        ),
        (json!({ "price_idr": "0" }), "price_idr", "Harga minimal 1."),
        (
            json!({ "price_idr": "1000000001" }),
            "price_idr",
            "Harga maksimal Rp1.000.000.000.",
        ),
        (
            json!({ "price_idr": "murah" }),
            "price_idr",
            "Harga harus berupa bilangan bulat.",
        ),
        (
            json!({ "commission_percent": "7.255" }),
            "commission_percent",
            "Komisi maksimal 2 angka di belakang koma.",
        ),
        (
            json!({ "commission_percent": "100.01" }),
            "commission_percent",
            "Komisi harus antara 0 dan 100.",
        ),
        (
            json!({ "commission_percent": "banyak" }),
            "commission_percent",
            "Komisi harus berupa angka.",
        ),
        (
            json!({ "rating": "4.85" }),
            "rating",
            "Penilaian maksimal 1 angka di belakang koma.",
        ),
        (json!({ "rating": "5.1" }), "rating", "Penilaian harus antara 0 dan 5."),
        (json!({ "sold_count": "-1" }), "sold_count", "Jumlah terjual minimal 0."),
        (
            json!({ "facts": { "colors": vec!["a"; 31] } }),
            "facts.colors",
            "Warna maksimal 30.",
        ),
        (
            json!({ "facts": { "sizes": ["M", "a".repeat(201)] } }),
            "facts.sizes.1",
            "Ukuran maksimal 200 karakter.",
        ),
        (
            json!({ "material_source": "seller_footage" }),
            "permission_note",
            "Catatan izin wajib diisi.",
        ),
        (
            json!({ "material_source": "purchased" }),
            "purchase_price_idr",
            "Harga beli wajib diisi.",
        ),
        (
            json!({ "material_source": "" }),
            "material_source",
            "Sumber bahan wajib diisi.",
        ),
        (
            json!({ "material_source": "pinjam" }),
            "material_source",
            "Pilihan sumber bahan tidak valid.",
        ),
    ] {
        create_product(&app, &owner, changes)
            .await
            .assert_invalid_messages(&[(field, message)]);
    }

    app.assert_database_count("products", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_product_keeps_its_own_link_but_not_another_one(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = create!(Product::factory() { url: LINK }).await?;
    create!(Product::factory() { url: "https://example.com/lain" }).await?;

    update_product(&app, &owner, &product, json!({ "name": "Nama baru" }))
        .await
        .assert_redirect_to_route(products::edit, &product);
    update_product(&app, &owner, &product, json!({ "url": "https://example.com/lain" }))
        .await
        .assert_invalid(&["url"]);

    let product = Product::find_or_fail(product.id).await?;
    assert_eq!(product.name, "Nama baru");
    assert_eq!(product.url, LINK);

    Ok(())
}

#[laravel::test]
async fn a_permission_note_is_kept_only_for_seller_footage(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = Product::factory().create().await?;

    for (source, stored) in [("seller_footage", Some("Izin lewat chat")), ("sample", None)] {
        update_product(
            &app,
            &owner,
            &product,
            json!({ "material_source": source, "permission_note": "Izin lewat chat" }),
        )
        .await
        .assert_redirect();

        let product = Product::find_or_fail(product.id).await?;
        assert_eq!(product.permission_note.as_deref(), stored);
    }

    Ok(())
}

#[laravel::test]
async fn saving_a_product_scores_its_unpicked_ideas_again(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let content = async |status: ContentStatus, mode: Option<Mode>| {
        create!(Content::factory() { product: &product, status, mode }).await
    };
    let idea = content(ContentStatus::Idea, None).await?;
    let rejected = content(ContentStatus::Rejected, None).await?;
    let picked = content(ContentStatus::Selected, Some(Mode::Manual)).await?;
    let foreign = Content::factory().create().await?;

    // Rp7.249 per order, 1.200 sold, and no material yet...
    update_product(&app, &owner, &product, json!({}))
        .await
        .assert_redirect();

    for before in [idea, rejected] {
        let after = Content::find_or_fail(before.id).await?;

        assert_eq!(after.score, 10 + 18 + 15);
        assert_eq!(after.score_breakdown.commission, 10);
        assert_eq!(after.score_breakdown.demand, 18);
        assert_eq!(after.score_breakdown.material, 0);
        assert_eq!(after.score_breakdown.visual, 15);
        assert_eq!(
            after.score_breakdown.visual_reason,
            before.score_breakdown.visual_reason
        );
    }
    for before in [picked, foreign] {
        let after = Content::find_or_fail(before.id).await?;

        assert_eq!(after.score, before.score);
        assert_eq!(after.score_breakdown, before.score_breakdown);
    }

    Ok(())
}

#[laravel::test]
async fn a_product_with_contents_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = Product::factory().create().await?;
    create!(Content::factory() { product: &product }).await?;

    app.delete(format!("/products/{}", product.id))
        .acting_as(&owner)
        .await
        .assert_invalid_messages(&[("product", "Arsipkan saja.")]);
    app.get(format!("/products/{}/edit", product.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("has_contents", true);

    app.assert_model_exists(&product).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_product_removes_its_files_and_keeps_its_cost(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let path = "media/2026/foto.png";
    storage::put(path, "isi").await?;
    create!(MediaFile {
        product: &product,
        kind: MediaKind::ProductPhoto,
        path,
        original_name: "foto.png",
        mime: "image/png",
        size_bytes: 3,
    })
    .await?;
    purchase_cost::record(product.id, 85_000).await?;

    app.delete(format!("/products/{}", product.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to_route(products::index, ());

    app.assert_model_missing(&product).await;
    app.assert_database_empty("media_files").await;
    app.assert_database_has("costs", json!({ "product_id": null, "amount_idr": 85_000 }))
        .await;
    disk.assert_missing(path).await;

    Ok(())
}

#[laravel::test]
async fn archiving_and_restoring_move_a_product_between_lists(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let archive = format!("/products/{}/archive", product.id);
    let assert_listed = async |active: usize, archived: usize| {
        for (url, count) in [("/products", active), ("/products?archived=true", archived)] {
            app.get(url)
                .acting_as(&owner)
                .await
                .assert_inertia()
                .component("Products/Index")
                .has_count("products.data", count);
        }
    };

    assert_listed(1, 0).await;
    app.post(&archive)
        .acting_as(&owner)
        .await
        .assert_redirect_to_route(products::edit, &product);
    assert_listed(0, 1).await;
    app.delete(&archive)
        .acting_as(&owner)
        .await
        .assert_redirect_to_route(products::edit, &product);
    assert_listed(1, 0).await;

    Ok(())
}

#[laravel::test]
async fn the_list_shows_commission_and_keeps_its_filter_on_page_two(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    for _ in 0..21 {
        create!(Product::factory() {
            price_idr: 99_999,
            commission_percent: "7.25".parse::<Decimal>()?,
            archived_at: laravel::now(),
        })
        .await?;
    }

    app.get("/products?archived=true")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("products.data", 20)
        .first("products.data", |product| {
            product
                .equals("commission_idr", 7_249)
                .equals("material_label", "Belum ada")
                .equals("photo_id", json!(null))
                .etc()
        })
        .satisfies("products.next_page_url", |url: String| {
            url.contains("archived=true") && url.contains("page=2")
        });
    app.get("/products?archived=true&page=2")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("products.data", 1);

    Ok(())
}

#[laravel::test]
async fn the_list_shows_the_first_photo_of_each_product(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let mut first_photos = Vec::new();

    for product in Product::factory().count(2).create().await? {
        // An older file of another kind is not the photo of the product...
        create!(MediaFile::factory() { product: &product, content_id: None::<u64>, kind: MediaKind::RawClip }).await?;
        let first = create!(MediaFile::factory() {
            product: &product,
            content_id: None::<u64>,
            kind: MediaKind::ProductPhoto,
        })
        .await?;
        create!(MediaFile::factory() {
            product: &product,
            content_id: None::<u64>,
            kind: MediaKind::ProductPhoto,
        })
        .await?;
        first_photos.push(first.id);
    }

    app.get("/products")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("products.data.0.photo_id", first_photos[1])
        .equals("products.data.1.photo_id", first_photos[0]);

    Ok(())
}
