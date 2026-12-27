use app::domain::content_status::required_checks;
use app::http::handlers::contents;
use app::models::{Content, ContentStatus, MaterialSource, MediaFile, Mode, Product, User};
use laravel::db::{self, values};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

/// Thursday 24 December 2026, 10:00 WIB.
const NOW: &str = "2026-12-24T03:00:00Z";
const LINK: &str = "https://www.tiktok.com/@contoh/video/7300000000000000001";
const MP4: &[u8] = b"\0\0\0\x18ftypisom\0\0\x02\0isomiso2";

fn time(text: &str) -> Timestamp {
    text.parse().expect("the test time is valid")
}

struct Owner<'a> {
    app: &'a Application,
    user: User,
}

impl<'a> Owner<'a> {
    async fn new(app: &'a Application) -> laravel::Result<Self> {
        app.travel_to(time(NOW));

        Ok(Self {
            app,
            user: User::factory().create().await?,
        })
    }

    async fn post(&self, content: &Content, action: &str, input: Value) -> TestResponse {
        self.app
            .post(format!("/contents/{}/{action}", content.id))
            .from(&format!("/contents/{}", content.id))
            .acting_as(&self.user)
            .json(input)
            .header("x-inertia", "true")
            .await
    }

    async fn put(&self, content: &Content, action: &str, input: Value) -> TestResponse {
        self.app
            .put(format!("/contents/{}/{action}", content.id))
            .from(&format!("/contents/{}", content.id))
            .acting_as(&self.user)
            .json(input)
            .header("x-inertia", "true")
            .await
    }

    async fn page(&self, content: &Content) -> TestResponse {
        self.app
            .get(format!("/contents/{}", content.id))
            .acting_as(&self.user)
            .await
    }
}

async fn content(status: ContentStatus) -> laravel::Result<Content> {
    let planned_at = (status == ContentStatus::Scheduled).then(|| time("2026-12-24T02:00:00Z"));

    create!(Content::factory() {
        status,
        mode: Mode::Manual,
        planned_at,
        created_at: time("2026-12-22T03:00:00Z"),
    })
    .await
}

async fn status(content: &Content) -> laravel::Result<ContentStatus> {
    Ok(Content::find_or_fail(content.id).await?.status)
}

async fn tick_all(content: &Content) -> laravel::Result<()> {
    for check in required_checks(false) {
        db::table("content_checks")
            .insert(values! { content_id: content.id, check_key: check.key })
            .await?;
    }

    Ok(())
}

#[laravel::test]
async fn a_picked_content_goes_live(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = Owner::new(&app).await?;
    let product = create!(Product::factory() { material_source: MaterialSource::Sample }).await?;
    let content = create!(Content::factory() {
        product: &product,
        status: ContentStatus::Selected,
        mode: Mode::Manual,
    })
    .await?;
    let mut brief: Value = serde_json::from_str(include_str!("fixtures/brief_manual.json"))?;
    brief["claims_used"] = json!([]);
    let done = |response: TestResponse| {
        response
            .assert_valid(&[])
            .assert_redirect_to_route(contents::show, &content);
    };

    done(
        owner
            .post(&content, "briefs", json!({ "payload": brief.to_string() }))
            .await,
    );
    done(owner.post(&content, "production", json!({})).await);
    assert_eq!(status(&content).await?, ContentStatus::Producing);

    let uploaded = app
        .post(format!("/contents/{}/final-videos", content.id))
        .acting_as(&owner.user)
        .attach("video", Attachment::from_data(MP4, "final.mp4"))
        .await;
    done(uploaded);
    done(owner.post(&content, "review", json!({})).await);

    let keys: Vec<_> = required_checks(false).map(|check| check.key).collect();
    let video = content.media_files().first_or_fail().await?;
    done(
        owner
            .put(&content, "checks", json!({ "video_id": video.id, "checks": keys }))
            .await,
    );
    owner
        .page(&content)
        .await
        .assert_inertia()
        .has_count("checks", 7)
        .equals("checks.6.is_checked", true)
        .equals("suggested_slot", "2026-12-24T12:00:00Z")
        .equals("actions.1", json!({ "action": "schedule", "locked_reason": null }));
    done(
        owner
            .post(&content, "schedule", json!({ "planned_at": "2026-12-24T19:00" }))
            .await,
    );
    assert_eq!(status(&content).await?, ContentStatus::Scheduled);

    app.travel_to(time("2026-12-24T12:10:00Z"));
    done(
        owner
            .post(
                &content,
                "publication",
                json!({ "tiktok_url": format!("{LINK}?is_from_webapp=1"), "published_at": "2026-12-24T19:05" }),
            )
            .await,
    );

    let live = Content::find_or_fail(content.id).await?;
    assert_eq!(live.status, ContentStatus::Published);
    assert_eq!(live.planned_at, Some(time("2026-12-24T12:00:00Z")));
    assert_eq!(live.published_at, Some(time("2026-12-24T12:05:00Z")));
    assert_eq!(live.tiktok_url.as_deref(), Some(LINK));

    owner
        .page(&content)
        .await
        .assert_inertia()
        .equals("content.tiktok_url", LINK)
        .equals("content.published_at", "2026-12-24T12:05:00Z")
        .equals("checks", json!([]))
        .equals("suggested_slot", json!(null))
        .has_count("history", 5)
        .equals("history.0.from_label", "Terjadwal")
        .equals("history.0.to_label", "Tayang")
        .equals("history.4.to_label", "Brief siap");

    Ok(())
}

#[laravel::test]
async fn production_and_review_say_what_is_missing(app: Application) -> laravel::Result<()> {
    let owner = Owner::new(&app).await?;
    let briefed = content(ContentStatus::Briefed).await?;
    let producing = content(ContentStatus::Producing).await?;

    owner
        .post(&briefed, "production", json!({}))
        .await
        .assert_invalid_messages(&[(
            "status",
            "Bahan produk belum ada. Tentukan sumber bahannya di halaman produk.",
        )]);
    owner
        .post(&producing, "review", json!({}))
        .await
        .assert_invalid_messages(&[("status", "Video final belum diunggah.")]);
    assert_eq!(status(&briefed).await?, ContentStatus::Briefed);
    assert_eq!(status(&producing).await?, ContentStatus::Producing);

    Ok(())
}

#[laravel::test]
async fn a_schedule_needs_a_complete_checklist_and_a_future_time(app: Application) -> laravel::Result<()> {
    let owner = Owner::new(&app).await?;
    let content = content(ContentStatus::Review).await?;
    let video = create!(MediaFile::factory() { content: &content }).await?;
    let schedule = async |planned_at: &str, message: &str| {
        owner
            .post(&content, "schedule", json!({ "planned_at": planned_at }))
            .await
            .assert_invalid_messages(&[("planned_at", message)]);
    };

    owner
        .put(
            &content,
            "checks",
            json!({ "video_id": video.id, "checks": ["no_face"] }),
        )
        .await
        .assert_valid(&[]);
    let missing: Vec<_> = required_checks(false)
        .filter(|check| check.key != "no_face")
        .map(|check| check.text)
        .collect();
    schedule(
        "2026-12-24T19:00",
        &format!("Checklist belum lengkap: {}.", missing.join("; ")),
    )
    .await;

    owner
        .put(&content, "checks", json!({ "video_id": video.id, "checks": [] }))
        .await
        .assert_valid(&[]);
    app.assert_database_empty("content_checks").await;
    tick_all(&content).await?;

    for (planned_at, message) in [
        ("", "Waktu tayang wajib diisi."),
        ("besok", "Format waktu tayang tidak dikenali. Pilih tanggal dan jam."),
        (
            "2026-02-30T19:00",
            "Format waktu tayang tidak dikenali. Pilih tanggal dan jam.",
        ),
        ("9999-12-31T23:59", "Waktu ini tidak bisa dipakai. Pilih tanggal lain."),
        // 10:00 WIB is now, while 10:00 UTC would still be ahead...
        ("2026-12-24T10:00", "Waktu tayang harus di masa depan."),
    ] {
        schedule(planned_at, message).await;
    }
    assert_eq!(status(&content).await?, ContentStatus::Review);

    Ok(())
}

#[laravel::test]
async fn an_unknown_check_is_refused(app: Application) -> laravel::Result<()> {
    let owner = Owner::new(&app).await?;
    let content = content(ContentStatus::Review).await?;
    let video = create!(MediaFile::factory() { content: &content }).await?;

    owner
        .put(
            &content,
            "checks",
            json!({ "video_id": video.id, "checks": ["no_face", "lainnya"] }),
        )
        .await
        .assert_invalid_messages(&[(
            "checks",
            "Checklist sudah berubah. Muat ulang halaman, lalu centang lagi.",
        )]);
    app.assert_database_empty("content_checks").await;

    Ok(())
}

#[laravel::test]
async fn ticks_for_a_replaced_video_are_refused(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = Owner::new(&app).await?;
    let content = content(ContentStatus::Review).await?;
    let old = create!(MediaFile::factory() { content: &content }).await?;

    // An old tab still shows the first video while another one brings a new video to Review...
    owner
        .post(&content, "revisions", json!({ "note": "Hook belum terbaca" }))
        .await
        .assert_valid(&[]);
    app.post(format!("/contents/{}/final-videos", content.id))
        .acting_as(&owner.user)
        .attach("video", Attachment::from_data(MP4, "baru.mp4"))
        .await
        .assert_valid(&[]);
    owner.post(&content, "review", json!({})).await.assert_valid(&[]);
    let new = MediaFile::query()
        .filter(MediaFile::is_current.eq(true))
        .first_or_fail()
        .await?;

    owner
        .put(&content, "checks", json!({ "video_id": old.id, "checks": ["no_face"] }))
        .await
        .assert_invalid_messages(&[(
            "status",
            "Videonya sudah diganti, jadi centang tadi tidak disimpan. Periksa video yang baru, lalu centang lagi.",
        )]);
    app.assert_database_empty("content_checks").await;

    owner
        .put(&content, "checks", json!({ "video_id": new.id, "checks": ["no_face"] }))
        .await
        .assert_valid(&[]);
    app.assert_database_count("content_checks", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_wrong_link_or_time_is_refused_beside_its_field(app: Application) -> laravel::Result<()> {
    let owner = Owner::new(&app).await?;
    let content = content(ContentStatus::Scheduled).await?;
    create!(Content::factory() {
        status: ContentStatus::Published,
        mode: Mode::Manual,
        published_at: time("2026-12-20T12:00:00Z"),
        tiktok_url: LINK,
        tiktok_video_id: "7300000000000000001",
    })
    .await?;
    let wrong_shape = "Tautan harus berbentuk https://www.tiktok.com/@nama/video/angka. Buka videonya di browser, lalu salin alamat dari bilah alamat.";
    let too_long = format!("{LINK}?{}", "a".repeat(2_048));

    for (link, message) in [
        ("", "Tautan video wajib diisi."),
        ("https://example.com/@contoh/video/73", wrong_shape),
        ("https://vt.tiktok.com/ZSabc123/", wrong_shape),
        (LINK, "Video TikTok ini sudah dipakai konten lain."),
        (&too_long, "Tautan video maksimal 2048 karakter."),
    ] {
        owner
            .post(
                &content,
                "publication",
                json!({ "tiktok_url": link, "published_at": "2026-12-24T09:00" }),
            )
            .await
            .assert_invalid_messages(&[("tiktok_url", message)]);
    }

    for (published_at, message) in [
        ("2026-12-24T10:01", "Waktu tayang tidak boleh di masa depan."),
        (
            "0026-12-24T09:00",
            "Waktu tayang tidak boleh sebelum konten ini dibuat. Periksa tanggal dan tahunnya.",
        ),
    ] {
        owner
            .post(
                &content,
                "publication",
                json!({ "tiktok_url": "https://www.tiktok.com/@contoh/video/2", "published_at": published_at }),
            )
            .await
            .assert_valid(&["tiktok_url"])
            .assert_invalid_messages(&[("published_at", message)]);
    }
    assert_eq!(status(&content).await?, ContentStatus::Scheduled);

    Ok(())
}

#[laravel::test]
async fn going_back_needs_a_reason(app: Application) -> laravel::Result<()> {
    let owner = Owner::new(&app).await?;

    for (from, action, field, label, to) in [
        (
            ContentStatus::Review,
            "revisions",
            "note",
            "Catatan revisi",
            ContentStatus::Producing,
        ),
        (
            ContentStatus::Scheduled,
            "schedule-cancellations",
            "reason",
            "Alasan",
            ContentStatus::Review,
        ),
        (
            ContentStatus::Producing,
            "archive",
            "reason",
            "Alasan",
            ContentStatus::Archived,
        ),
    ] {
        let content = content(from).await?;
        tick_all(&content).await?;

        for (text, message) in [
            ("   ".to_owned(), format!("{label} wajib diisi.")),
            ("a".repeat(1_001), format!("{label} maksimal 1000 karakter.")),
        ] {
            owner
                .post(&content, action, json!({ field: text }))
                .await
                .assert_invalid_messages(&[(field, &message)]);
        }
        assert_eq!(status(&content).await?, from);

        owner
            .post(&content, action, json!({ field: "Kerah tidak fokus" }))
            .await
            .assert_valid(&[])
            .assert_redirect_to_route(contents::show, &content);
        assert_eq!(status(&content).await?, to);
        owner
            .page(&content)
            .await
            .assert_inertia()
            .equals("history.0.note", "Kerah tidak fokus")
            .equals("content.planned_at", json!(null));
    }

    Ok(())
}

#[laravel::test]
async fn the_mode_changes_only_to_another_open_one(app: Application) -> laravel::Result<()> {
    let owner = Owner::new(&app).await?;
    let content = content(ContentStatus::Briefed).await?;

    for (mode, message) in [
        ("", "Mode wajib diisi."),
        ("ai", "Mode AI belum diaktifkan."),
        ("manual", "Mode AI belum diaktifkan."),
    ] {
        owner
            .put(&content, "mode", json!({ "mode": mode }))
            .await
            .assert_invalid_messages(&[("mode", message)]);
    }

    let from_ai = create!(Content::factory() { status: ContentStatus::Briefed, mode: Mode::Ai }).await?;
    owner
        .put(&from_ai, "mode", json!({ "mode": "manual" }))
        .await
        .assert_redirect_to_route(contents::show, &from_ai);
    assert_eq!(status(&from_ai).await?, ContentStatus::Selected);
    assert_eq!(status(&content).await?, ContentStatus::Briefed);

    Ok(())
}

/// Another tab moved the content on, so the page no longer shows the form that sent the action.
#[laravel::test]
async fn an_action_from_a_stale_tab_is_refused_under_the_status(app: Application) -> laravel::Result<()> {
    let owner = Owner::new(&app).await?;
    let content = content(ContentStatus::Archived).await?;
    let time = "2026-12-24T19:00";

    for (action, input) in [
        ("production", json!({})),
        ("review", json!({})),
        ("revisions", json!({ "note": "Ulangi" })),
        ("schedule", json!({ "planned_at": time })),
        ("schedule-cancellations", json!({ "reason": "Batal" })),
        ("publication", json!({ "tiktok_url": LINK, "published_at": time })),
        ("archive", json!({ "reason": "Batal" })),
    ] {
        owner
            .post(&content, action, input)
            .await
            .assert_invalid_messages(&[("status", "Aksi ini tidak tersedia untuk konten berstatus Diarsipkan.")]);
    }
    for (action, input) in [
        ("mode", json!({ "mode": "manual" })),
        ("checks", json!({ "video_id": 1, "checks": ["no_face"] })),
    ] {
        owner.put(&content, action, input).await.assert_invalid(&["status"]);
    }
    assert!(MediaFile::query().get().await?.is_empty());
    assert_eq!(content.status_logs().count().await?, 0);

    Ok(())
}
