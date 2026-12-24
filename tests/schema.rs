use app::models::{
    AppSettings, Brief, Content, ContentStatus, Cost, MaterialSource, MediaFile, MediaKind, Mode, Product,
};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

const LINK: &str = "https://www.tiktok.com/@affix/video/7300000000000000001";

/// Assert that a constraint refuses the write, keeping the test's transaction usable.
macro_rules! assert_refused {
    ($violation:expr, $write:expr) => {
        let error = db::transaction(async |_| $write.await)
            .await
            .err()
            .expect("the database accepted the row");

        assert!($violation(&error), "{error}");
    };
}

#[laravel::test]
async fn a_mode_is_required_after_an_idea_is_selected(_app: Application) -> laravel::Result<()> {
    for status in ContentStatus::VARIANTS {
        // Fill everything other statuses need, so only the mode can be refused...
        let content = || {
            create!(Content::factory() {
                status,
                planned_at: laravel::now(),
                published_at: laravel::now(),
                tiktok_url: LINK,
            })
        };

        if matches!(status, ContentStatus::Idea | ContentStatus::Rejected) {
            content().await?.delete().await?;
        } else {
            assert_refused!(db::is_check_violation, content());
            content().mode(Mode::Manual).await?.delete().await?;
        }
    }

    Ok(())
}

#[laravel::test]
async fn a_scheduled_content_needs_a_planned_time(_app: Application) -> laravel::Result<()> {
    let content = || create!(Content::factory() { status: ContentStatus::Scheduled, mode: Mode::Manual });

    assert_refused!(db::is_check_violation, content());
    content().planned_at(laravel::now()).await?;

    Ok(())
}

#[laravel::test]
async fn a_published_content_needs_a_time_and_a_link(_app: Application) -> laravel::Result<()> {
    let content = || create!(Content::factory() { status: ContentStatus::Published, mode: Mode::Manual });

    assert_refused!(db::is_check_violation, content().published_at(laravel::now()));
    assert_refused!(db::is_check_violation, content().tiktok_url(LINK));
    content().published_at(laravel::now()).tiktok_url(LINK).await?;

    Ok(())
}

#[laravel::test]
async fn a_content_has_one_active_brief(_app: Application) -> laravel::Result<()> {
    let content = Content::factory().create().await?;
    let brief = |version: i16, is_active: bool| create!(Brief::factory() { content: &content, version, is_active });

    brief(1, false).await?;
    brief(2, true).await?;
    assert_refused!(db::is_unique_violation, brief(3, true));
    brief(3, false).await?;

    Ok(())
}

#[laravel::test]
async fn a_content_has_one_current_final_video(_app: Application) -> laravel::Result<()> {
    let content = Content::factory().create().await?;
    let file =
        |kind: MediaKind, is_current: bool| create!(MediaFile::factory() { content: &content, kind, is_current });

    file(MediaKind::FinalVideo, false).await?;
    file(MediaKind::FinalVideo, true).await?;
    assert_refused!(db::is_unique_violation, file(MediaKind::FinalVideo, true));
    file(MediaKind::RawClip, true).await?;
    file(MediaKind::RawClip, true).await?;

    Ok(())
}

#[laravel::test]
async fn a_media_file_belongs_to_a_product_or_a_content(_app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    let content = Content::factory().create().await?;

    assert_refused!(
        db::is_check_violation,
        create!(MediaFile::factory() { content: &content, product: &product })
    );
    create!(MediaFile::factory() { content_id: None, product: &product, kind: MediaKind::ProductPhoto }).await?;

    Ok(())
}

#[laravel::test]
async fn seller_footage_needs_a_permission_note(_app: Application) -> laravel::Result<()> {
    let product = || create!(Product::factory() { material_source: MaterialSource::SellerFootage });

    assert_refused!(db::is_check_violation, product());
    assert_refused!(db::is_check_violation, product().permission_note("  "));
    product().permission_note("Izin lewat chat toko").await?;

    Ok(())
}

#[laravel::test]
async fn a_product_with_contents_cannot_be_deleted(_app: Application) -> laravel::Result<()> {
    let content = Content::factory().create().await?;
    let product = Product::find_or_fail(content.product_id).await?;

    // PostgreSQL 18 reports RESTRICT with a code that `is_foreign_key_violation` does not know...
    assert_refused!(
        |error: &laravel::Error| error.to_string().contains("contents_product_id_fkey"),
        product.clone().delete()
    );
    content.delete().await?;
    product.delete().await?;

    Ok(())
}

#[laravel::test]
async fn a_deleted_product_keeps_its_costs(_app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    let cost = create!(Cost::factory() { product: &product }).await?;

    product.delete().await?;

    assert_eq!(Cost::find_or_fail(cost.id).await?.product_id, None);

    Ok(())
}

#[laravel::test]
async fn the_settings_are_one_row_with_ai_video_off(_app: Application) -> laravel::Result<()> {
    let settings = AppSettings::query().get().await?;

    assert_eq!(settings.len(), 1);
    assert_eq!(settings[0].weekly_target, 3);
    assert!(!settings[0].ai_video_enabled);

    assert_refused!(
        db::is_check_violation,
        db::query!("INSERT INTO app_settings (id) VALUES (2)").insert()
    );
    assert_refused!(
        db::is_check_violation,
        db::query!("UPDATE app_settings SET ai_video_enabled = true").update()
    );

    Ok(())
}
