use std::fs::{self, File};
use std::io::Write;

use app::http::handlers::contents;
use app::models::{Content, ContentStatus, MediaFile, MediaKind, Mode, Product, User};
use app::testing::{committing_app, stop_waiting_request, stored_files};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const MP4: &[u8] = b"\0\0\0\x18ftypisom\0\0\x02\0isomiso2";
const MOV: &[u8] = b"\0\0\0\x14ftypqt  \0\0\x02\0qt  ";
const LIMIT: u64 = 500 * 1024 * 1024;

async fn content(status: ContentStatus) -> laravel::Result<Content> {
    let planned_at = (status == ContentStatus::Scheduled).then(|| laravel::now().timestamp());

    create!(Content::factory() { status, mode: Mode::Manual, planned_at }).await
}

async fn upload(app: &Application, owner: &User, content: &Content, video: Attachment) -> TestResponse {
    app.post(format!("/contents/{}/final-videos", content.id))
        .from(&format!("/contents/{}", content.id))
        .acting_as(owner)
        .attach("video", video)
        .await
}

async fn watch(app: &Application, owner: &User, video: &MediaFile, range: &str) -> TestResponse {
    app.get(format!("/final-videos/{}", video.id))
        .acting_as(owner)
        .header("range", range)
        .await
}

#[laravel::test]
async fn a_replaced_video_keeps_its_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let content = content(ContentStatus::Producing).await?;

    upload(&app, &owner, &content, Attachment::from_data(MP4, "satu.mp4"))
        .await
        .assert_redirect_to_route(contents::show, &content);
    upload(&app, &owner, &content, Attachment::from_data(MOV, "dua.mov"))
        .await
        .assert_redirect_to_route(contents::show, &content);

    let videos = content.media_files().order_by(MediaFile::id.asc()).get().await?;
    let kept: Vec<_> = videos
        .iter()
        .map(|video| (video.original_name.as_str(), video.mime.as_str(), video.is_current))
        .collect();
    assert_eq!(
        kept,
        [("satu.mp4", "video/mp4", false), ("dua.mov", "video/quicktime", true)]
    );
    for video in &videos {
        assert_eq!(video.kind, MediaKind::FinalVideo);
        assert!(!video.path.contains("satu") && !video.path.contains("dua"));
        disk.assert_exists(&video.path).await;
    }

    app.get(format!("/contents/{}", content.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("video.id", videos[1].id)
        .equals("video.original_name", "dua.mov")
        .equals("video.size_bytes", MOV.len());

    Ok(())
}

#[laravel::test]
async fn a_refused_video_stores_nothing(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let content = content(ContentStatus::Producing).await?;
    let too_large = std::env::temp_dir().join(format!("affix-{}.mp4", std::process::id()));
    let mut file = File::create(&too_large)?;
    file.write_all(MP4)?;
    file.set_len(LIMIT + 1)?;
    let refused = upload(&app, &owner, &content, Attachment::from_path(&too_large)).await;
    // Before any check, so a failing one does not leave 500 MB behind...
    fs::remove_file(&too_large)?;
    refused.assert_invalid_messages(&[("video", "Video terlalu besar, maksimal 500 MB.")]);

    for (video, message) in [
        (
            Attachment::from_data("bukan video", "palsu.mp4"),
            "Video harus berupa berkas mp4, mov.",
        ),
        (
            Attachment::from_data(&b"GIF89a\x01\0\x01\0\0\0\0;"[..], "gambar.mp4"),
            "Video harus berupa berkas mp4, mov.",
        ),
    ] {
        upload(&app, &owner, &content, video)
            .await
            .assert_invalid_messages(&[("video", message)]);
    }

    app.post(format!("/contents/{}/final-videos", content.id))
        .from(&format!("/contents/{}", content.id))
        .acting_as(&owner)
        .await
        .assert_invalid_messages(&[("video", "Video wajib diisi.")]);

    app.assert_database_empty("media_files").await;
    assert!(stored_files().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_video_is_replaced_only_in_production(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;

    for status in [
        ContentStatus::Idea,
        ContentStatus::Briefed,
        ContentStatus::Review,
        ContentStatus::Scheduled,
    ] {
        let content = content(status).await?;

        upload(&app, &owner, &content, Attachment::from_data(MP4, "video.mp4"))
            .await
            .assert_invalid_messages(&[(
                "status",
                &format!("Aksi ini tidak tersedia untuk konten berstatus {}.", status.label()),
            )]);
    }

    app.assert_database_empty("media_files").await;
    assert!(stored_files().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_stopped_upload_leaves_nothing(_app: Application) -> laravel::Result<()> {
    let app = committing_app().await?;

    app.scope(async || {
        let _disk = storage::fake("local")?;
        let owner = User::factory().create().await?;
        let content = content(ContentStatus::Producing).await?;
        let mut lock = db::begin().await?;
        lock.scope(async |_| Content::find_locked(content.id).await).await?;

        let request = upload(&app, &owner, &content, Attachment::from_data(MP4, "video.mp4"));
        let stopped = stop_waiting_request(request, lock).await;
        let rows = content.media_files().count().await;
        let product_id = content.product_id;

        // Nothing rolls these rows back, so delete them before anything can fail the test...
        content.delete().await?;
        Product::query().filter(Product::id.eq(product_id)).delete().await?;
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
async fn a_video_plays_from_any_point(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let video = MediaFile::factory().create().await?;
    storage::put(&video.path, "0123456789").await?;

    let whole = app.get(format!("/final-videos/{}", video.id)).acting_as(&owner).await;
    whole
        .assert_ok()
        .assert_header("content-type", "video/mp4")
        .assert_header("accept-ranges", "bytes")
        .assert_header("x-content-type-options", "nosniff");
    assert_eq!(whole.text(), "0123456789");

    for (range, sent, content) in [
        ("bytes=2-4", "bytes 2-4/10", "234"),
        ("bytes=7-", "bytes 7-9/10", "789"),
        ("bytes=-2", "bytes 8-9/10", "89"),
        ("bytes=8-999", "bytes 8-9/10", "89"),
    ] {
        let part = watch(&app, &owner, &video, range).await;
        part.assert_status(206).assert_header("content-range", sent);
        assert_eq!(part.text(), content);
    }

    watch(&app, &owner, &video, "bytes=10-")
        .await
        .assert_status(416)
        .assert_header("content-range", "bytes */10");

    Ok(())
}

#[laravel::test]
async fn only_final_videos_are_reachable(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let missing = MediaFile::factory().create().await?;
    let photo = create!(MediaFile {
        product: Product::factory(),
        kind: MediaKind::ProductPhoto,
        path: "media/2026/foto.png",
        original_name: "foto.png",
        mime: "image/png",
        size_bytes: 4,
    })
    .await?;
    storage::put(&photo.path, "foto").await?;

    for file in [&missing, &photo] {
        watch(&app, &owner, file, "bytes=0-1").await.assert_not_found();
    }

    Ok(())
}
