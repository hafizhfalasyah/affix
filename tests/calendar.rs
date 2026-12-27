use app::models::{Content, ContentStatus, Mode, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn time(text: &str) -> Timestamp {
    text.parse().expect("the test time is valid")
}

async fn scheduled(title: &str, planned_at: &str) -> laravel::Result<Content> {
    create!(Content::factory() {
        title,
        status: ContentStatus::Scheduled,
        mode: Mode::Manual,
        planned_at: time(planned_at),
    })
    .await
}

#[laravel::test]
async fn a_week_runs_from_monday_to_sunday_in_wib(app: Application) -> laravel::Result<()> {
    // Thursday 24 December 2026, 10:00 WIB...
    app.travel_to(time("2026-12-24T03:00:00Z"));
    let owner = User::factory().create().await?;

    scheduled("Minggu sebelumnya", "2026-12-20T16:59:00Z").await?;
    scheduled("Senin 00.00", "2026-12-20T17:00:00Z").await?;
    scheduled("Minggu malam", "2026-12-27T16:59:00Z").await?;
    scheduled("Senin berikutnya", "2026-12-27T17:00:00Z").await?;
    create!(Content::factory() {
        title: "Sudah tayang",
        status: ContentStatus::Published,
        mode: Mode::Manual,
        planned_at: time("2026-12-10T12:00:00Z"),
        published_at: time("2026-12-22T12:00:00Z"),
        tiktok_url: "https://www.tiktok.com/@contoh/video/1",
        tiktok_video_id: "1",
    })
    .await?;
    create!(Content::factory() {
        title: "Diarsipkan",
        status: ContentStatus::Archived,
        mode: Mode::Manual,
        planned_at: time("2026-12-22T12:00:00Z"),
    })
    .await?;

    for url in ["/calendar", "/calendar?week=2026-12-21", "/calendar?week=2026-12-27"] {
        let page = app.get(url).acting_as(&owner).await;

        page.assert_ok()
            .assert_inertia()
            .component("Calendar/Index")
            .has_count("days", 7)
            .equals("days.0.date", "2026-12-21")
            .has_count("days.0.contents", 1)
            .equals("days.0.contents.0.title", "Senin 00.00")
            .has_count("days.1.contents", 1)
            .equals("days.1.contents.0.title", "Sudah tayang")
            .equals("days.1.contents.0.status_label", "Tayang")
            .equals("days.1.contents.0.at", "2026-12-22T12:00:00Z")
            .equals("days.2.contents", json!([]))
            .equals("days.6.date", "2026-12-27")
            .has_count("days.6.contents", 1)
            .equals("days.6.contents.0.title", "Minggu malam")
            .equals("today", "2026-12-24")
            .equals("is_current_week", true)
            .equals("previous_week", "2026-12-20")
            .equals("next_week", "2026-12-28");
    }

    app.get("/calendar?week=2026-12-28")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("is_current_week", false)
        .equals("days.0.contents.0.title", "Senin berikutnya");

    Ok(())
}

#[laravel::test]
async fn an_unusable_week_opens_the_current_one(app: Application) -> laravel::Result<()> {
    app.travel_to(time("2026-12-24T03:00:00Z"));
    let owner = User::factory().create().await?;

    for week in ["9999-12-31", "-9999-01-01", "2026-02-30", "besok", ""] {
        app.get(format!("/calendar?week={week}"))
            .acting_as(&owner)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("days.0.date", "2026-12-21")
            .equals("is_current_week", true);
    }

    Ok(())
}
