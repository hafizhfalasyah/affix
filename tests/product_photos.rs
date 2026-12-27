use app::http::handlers::products;
use app::models::{MediaFile, MediaKind, Product, User};
use app::testing::{committing_app, stop_waiting_request, stored_files};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const JPEG: &[u8] = b"\xFF\xD8\xFF\xE0\x00\x10JFIF\x00\x01\x01\x00\x00\x01\x00\x01\x00\x00\xFF\xD9";
const GIF: &[u8] = b"GIF89a\x01\x00\x01\x00\x00\x00\x00;";

async fn upload(app: &Application, owner: &User, product: &Product, photos: Vec<Attachment>) -> TestResponse {
    let mut request = app
        .post(format!("/products/{}/photos", product.id))
        .from(&format!("/products/{}/edit", product.id))
        .acting_as(owner);

    for photo in photos {
        request = request.attach("photos[]", photo);
    }

    request.await
}

fn png(name: &str) -> Attachment {
    Attachment::fake_image(name, 9, 16)
}

#[laravel::test]
async fn real_photos_are_stored_and_shown(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let product = Product::factory().create().await?;

    upload(
        &app,
        &owner,
        &product,
        vec![
            png("depan.png"),
            Attachment::from_data(JPEG, "belakang.jpg"),
            Attachment::from_path("resources/images/frames-dark.webp"),
        ],
    )
    .await
    .assert_redirect_to_route(products::edit, &product);

    let photos = MediaFile::query().order_by(MediaFile::id.asc()).get().await?;
    let types: Vec<_> = photos.iter().map(|photo| photo.mime.as_str()).collect();

    assert_eq!(types, ["image/png", "image/jpeg", "image/webp"]);
    assert_eq!(photos[0].original_name, "depan.png");
    assert!(photos[0].path.starts_with("media/"));
    assert!(!photos[0].path.contains("depan"));
    assert_eq!(stored_files().await?.len(), 3);

    app.get(format!("/product-photos/{}", photos[1].id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg")
        .assert_header("x-content-type-options", "nosniff");
    app.get(format!("/products/{}/edit", product.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("photos.0", json!({ "id": photos[0].id, "original_name": "depan.png" }));

    Ok(())
}

#[laravel::test]
async fn one_refused_file_stores_nothing(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let mut too_large = JPEG.to_vec();
    too_large.resize(10 * 1024 * 1024 + 1, 0);

    for (file, message) in [
        (
            Attachment::from_data("bukan gambar", "palsu.jpg"),
            "Foto harus berupa berkas jpg, png, webp.",
        ),
        (
            Attachment::from_data(GIF, "gerak.jpg"),
            "Foto harus berupa berkas jpg, png, webp.",
        ),
        (
            Attachment::from_data("<svg xmlns=\"http://www.w3.org/2000/svg\"/>", "gambar.svg"),
            "Foto harus berupa berkas jpg, png, webp.",
        ),
        (
            Attachment::from_data(too_large, "besar.jpg"),
            "Foto terlalu besar, maksimal 10240 KB.",
        ),
    ] {
        upload(&app, &owner, &product, vec![png("baik.png"), file])
            .await
            .assert_valid(&["photos.0"])
            .assert_invalid_messages(&[("photos.1", message)]);
    }

    app.assert_database_empty("media_files").await;
    assert!(stored_files().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_product_holds_at_most_eight_photos(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let photos = |count: usize| (0..count).map(|_| png("foto.png")).collect::<Vec<_>>();

    upload(&app, &owner, &product, vec![])
        .await
        .assert_invalid_messages(&[("photos", "Foto wajib diisi.")]);
    upload(&app, &owner, &product, photos(9))
        .await
        .assert_invalid_messages(&[("photos", "Foto maksimal 8.")]);
    upload(&app, &owner, &product, photos(7)).await.assert_redirect();
    upload(&app, &owner, &product, photos(2))
        .await
        .assert_invalid_messages(&[("photos", "Produk ini sudah punya 7 foto. Maksimal 8 foto.")]);

    app.assert_database_count("media_files", 7).await;
    assert_eq!(stored_files().await?.len(), 7);

    upload(&app, &owner, &product, photos(1)).await.assert_redirect();
    app.assert_database_count("media_files", 8).await;

    Ok(())
}

#[laravel::test]
async fn a_stopped_upload_leaves_nothing(_app: Application) -> laravel::Result<()> {
    let app = committing_app().await?;

    app.scope(async || {
        let _disk = storage::fake("local")?;
        let owner = User::factory().create().await?;
        let product = Product::factory().create().await?;
        let mut lock = db::begin().await?;
        lock.scope(async |_| Product::lock(product.id).await).await?;

        let stopped = stop_waiting_request(upload(&app, &owner, &product, vec![png("foto.png")]), lock).await;
        let rows = product.media_files().count().await;

        // Nothing rolls these rows back, and deleting the product deletes its photos...
        product.delete().await?;
        owner.delete().await?;

        let (during, left) = stopped?;
        assert_eq!(during.len(), 1);
        assert!(left.is_empty(), "the stopped upload left {left:?}");
        assert_eq!(rows?, 0);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn deleting_a_photo_removes_its_file(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let product = Product::factory().create().await?;
    upload(&app, &owner, &product, vec![png("satu.png"), png("dua.png")]).await;
    let photo = MediaFile::query().order_by(MediaFile::id.asc()).first_or_fail().await?;

    app.delete(format!("/product-photos/{}", photo.id))
        .from(&format!("/products/{}/edit", product.id))
        .acting_as(&owner)
        .await
        .assert_redirect_back();

    app.assert_model_missing(&photo).await;
    let left = stored_files().await?;
    assert_eq!(left.len(), 1);
    assert!(!left.contains(&photo.path));

    Ok(())
}

#[laravel::test]
async fn only_product_photos_are_reachable(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let video = MediaFile::factory().create().await?;
    storage::put(&video.path, "video").await?;
    let missing = create!(MediaFile {
        product: &product,
        kind: MediaKind::ProductPhoto,
        path: "media/2026/hilang.png",
        original_name: "hilang.png",
        mime: "image/png",
        size_bytes: 1,
    })
    .await?;

    app.get(format!("/product-photos/{}", video.id))
        .acting_as(&owner)
        .await
        .assert_not_found();
    app.delete(format!("/product-photos/{}", video.id))
        .acting_as(&owner)
        .await
        .assert_not_found();
    app.get(format!("/product-photos/{}", missing.id))
        .acting_as(&owner)
        .await
        .assert_not_found();

    app.assert_model_exists(&video).await;
    disk.assert_exists(&video.path).await;

    Ok(())
}
