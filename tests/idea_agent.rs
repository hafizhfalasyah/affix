use app::ai::agents::idea_agent::{IdeaOutput, prompt_for};
use app::models::{Content, Cost, Evaluation, MaterialSource, Product, ProductFacts, TrendReference};
use laravel::ai::Schema;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn the_prompt_holds_product_data_and_nothing_private(_app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory() {
        name: "Kemeja flanel",
        category: "Kemeja",
        url: "https://example.com/tautan-rahasia",
        shop_name: "Toko Rahasia",
        price_idr: 123_456,
        commission_percent: "17.31".parse::<laravel::numeric::Decimal>()?,
        sold_count: 4_321,
        facts: (ProductFacts { materials: vec!["Katun flanel".into()], ..ProductFacts::default() }),
        buyer_notes: "Kainnya adem",
        material_source: MaterialSource::SellerFootage,
        permission_note: "Izin rahasia",
    })
    .await?;
    create!(Cost::factory() { product: &product, amount_idr: 98_765, note: "Biaya rahasia" }).await?;
    create!(TrendReference::factory() {
        product: &product,
        url: "https://example.com/video-rahasia",
        hook_note: "Kerah ditarik",
    })
    .await?;
    let content = create!(Content::factory() { product: &product, title: "Tes kerah" }).await?;
    create!(Evaluation::factory() { content: &content, lesson: "Hook lebih singkat" }).await?;

    let prompt = prompt_for(&product).await?;

    for expected in [
        "Kemeja flanel",
        "123456",
        "4321",
        "Katun flanel",
        "Kainnya adem",
        "Rekaman penjual",
        "Kerah ditarik",
        "Tes kerah",
        "Hook lebih singkat",
    ] {
        assert!(prompt.contains(expected), "{expected} is missing");
    }
    for private in ["ahasia", "https://", "17.31", "98765"] {
        assert!(!prompt.contains(private), "{private} must not be sent");
    }
    assert_eq!(
        serde_json::from_str::<Value>(&prompt)?["konten_sebelumnya"][0]["id"],
        content.id
    );

    Ok(())
}

#[laravel::test]
async fn the_prompt_is_bounded_and_prefers_recent_data(_app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    let other = Product::factory().create().await?;
    create!(TrendReference::factory() { product: &product, hook_note: "milik produk" }).await?;
    create!(TrendReference::factory() { product: &other, hook_note: "milik produk lain" }).await?;
    TrendReference::factory().count(6).create().await?;
    create!(Content::factory() { product: &product, title: "konten paling lama" }).await?;
    Content::factory()
        .for_(Content::product, &product)
        .count(20)
        .create()
        .await?;
    create!(Content::factory() { product: &other, title: "konten produk lain" }).await?;
    create!(Evaluation::factory() { lesson: "pelajaran paling lama" }).await?;
    Evaluation::factory().count(5).create().await?;

    let prompt = prompt_for(&product).await?;
    let data: Value = serde_json::from_str(&prompt)?;
    let count = |key: &str| data[key].as_array().map(Vec::len);

    assert_eq!(count("referensi"), Some(5));
    assert_eq!(data["referensi"][0]["hook"], "milik produk");
    assert_eq!(count("konten_sebelumnya"), Some(20));
    assert_eq!(count("pelajaran"), Some(5));
    for left_out in [
        "milik produk lain",
        "konten paling lama",
        "konten produk lain",
        "pelajaran paling lama",
    ] {
        assert!(!prompt.contains(left_out), "{left_out} must be left out");
    }

    Ok(())
}

#[laravel::test]
async fn the_schema_names_every_allowed_value(_app: Application) {
    let schema = IdeaOutput::schema().to_string();

    for value in ["product_test", "before_after", "trust", "visual_score", "similar_to_id"] {
        assert!(schema.contains(value), "{value} is missing");
    }
}
