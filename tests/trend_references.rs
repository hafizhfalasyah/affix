use app::http::handlers::trend_references;
use app::models::{Product, TrendReference, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

const LINK: &str = "https://www.tiktok.com/@contoh/video/123";

/// A complete form, with the given fields changed.
fn form(changes: Value) -> Value {
    let mut form = json!({
        "url": LINK,
        "hook_note": "Kerah ditarik kuat",
        "format_note": "Tiga tes berurutan",
        "why_it_works": "Keraguan pembeli langsung dijawab",
        "product_id": "",
    });

    for (field, value) in changes.as_object().expect("the changes are an object") {
        form[field] = value.clone();
    }

    form
}

#[laravel::test]
async fn the_owner_keeps_notes_on_videos(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = create!(Product::factory() { name: "Kemeja flanel" }).await?;

    app.post("/trend-references")
        .acting_as(&owner)
        .json(form(json!({})))
        .await
        .assert_redirect_to_route(trend_references::index, ());
    let reference = TrendReference::query().first_or_fail().await?;
    assert_eq!(reference.url, LINK);
    assert_eq!(reference.product_id, None);

    app.put(format!("/trend-references/{}", reference.id))
        .acting_as(&owner)
        .json(form(json!({ "hook_note": "Kerah dicuci", "product_id": product.id })))
        .await
        .assert_redirect_to_route(trend_references::index, ());
    app.get("/trend-references")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("TrendReferences/Index")
        .equals(
            "references.data",
            json!([{
                "id": reference.id,
                "hook_note": "Kerah dicuci",
                "format_note": "Tiga tes berurutan",
                "product_name": "Kemeja flanel",
            }]),
        );

    app.delete(format!("/trend-references/{}", reference.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to_route(trend_references::index, ());
    app.assert_model_missing(&reference).await;

    Ok(())
}

#[laravel::test]
async fn each_wrong_field_is_explained_in_indonesian(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    for (changes, field, message) in [
        (json!({ "url": "" }), "url", "Tautan wajib diisi."),
        (
            json!({ "url": "http://www.tiktok.com/@contoh/video/123" }),
            "url",
            "Tautan harus diawali https://.",
        ),
        (
            json!({ "url": "javascript:alert(1)" }),
            "url",
            "Tautan harus diawali https://.",
        ),
        (json!({ "hook_note": "" }), "hook_note", "Hook wajib diisi."),
        (
            json!({ "format_note": "a".repeat(1_001) }),
            "format_note",
            "Format maksimal 1000 karakter.",
        ),
        (
            json!({ "why_it_works": "" }),
            "why_it_works",
            "Alasan berhasil wajib diisi.",
        ),
        (
            json!({ "product_id": 999_999 }),
            "product_id",
            "Pilihan produk tidak valid.",
        ),
    ] {
        app.post("/trend-references")
            .acting_as(&owner)
            .json(form(changes))
            .await
            .assert_invalid_messages(&[(field, message)]);
    }

    app.assert_database_empty("trend_references").await;

    Ok(())
}

#[laravel::test]
async fn a_note_keeps_its_product_after_the_product_is_archived(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let active = Product::factory().create().await?;
    let archived = create!(Product::factory() { archived_at: laravel::now() }).await?;
    let reference = create!(TrendReference::factory() { product: &archived }).await?;

    app.get("/trend-references/create")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("product_options", 1)
        .equals("product_options.0.id", active.id);
    app.get(format!("/trend-references/{}/edit", reference.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("TrendReferences/Edit")
        .has_count("product_options", 2)
        .equals("product_options.1.id", archived.id);

    app.put(format!("/trend-references/{}", reference.id))
        .acting_as(&owner)
        .json(form(json!({ "product_id": archived.id })))
        .await
        .assert_redirect();
    let reference = TrendReference::find_or_fail(reference.id).await?;
    assert_eq!(reference.product_id, Some(archived.id));

    Ok(())
}
