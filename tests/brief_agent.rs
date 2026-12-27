use app::ai::agents::brief_agent::prompt_for;
use app::models::{Content, Cost, Evaluation, MaterialSource, Product, ProductFacts, TrendReference};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_prompt_holds_the_idea_and_nothing_private(_app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory() {
        name: "Kemeja flanel",
        url: "https://example.com/tautan-rahasia",
        shop_name: "Toko Rahasia",
        price_idr: 123_456,
        commission_percent: "17.31".parse::<Decimal>()?,
        facts: (ProductFacts { materials: vec!["Katun flanel".into()], ..ProductFacts::default() }),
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
    let content = create!(Content::factory() {
        product: &product,
        title: "Tes kerah",
        angle: "Ditarik lalu dicuci",
        target_duration_sec: 32,
    })
    .await?;
    create!(Evaluation::factory() { content: &content, lesson: "Hook lebih singkat" }).await?;

    let prompt = prompt_for(&content, &product).await?;

    for expected in [
        "Tes kerah",
        "Ditarik lalu dicuci",
        "tepat di detik 32",
        "DATA PRODUK\n{",
        "Kemeja flanel",
        "123456",
        "Katun flanel",
        "CATATAN RISET\n{",
        "Kerah ditarik",
        "Hook lebih singkat",
        // Only filled facts may back a claim...
        r#"["facts.materials","price_idr"]"#,
    ] {
        assert!(prompt.contains(expected), "{expected} is missing");
    }
    for private in ["ahasia", "https://", "17.31", "98765"] {
        assert!(!prompt.contains(private), "{private} must not be sent");
    }

    Ok(())
}

#[laravel::test]
async fn the_prompt_has_three_references_and_lessons(_app: Application) -> laravel::Result<()> {
    let content = Content::factory().create().await?;
    let product = Product::find_or_fail(content.product_id).await?;
    TrendReference::factory().count(4).create().await?;
    Evaluation::factory().count(4).create().await?;
    create!(TrendReference::factory() { product: &product, hook_note: "milik produk" }).await?;

    let prompt = prompt_for(&content, &product).await?;
    let (_, research) = prompt
        .split_once("CATATAN RISET\n")
        .expect("the prompt has research notes");
    let research: serde_json::Value = serde_json::from_str(research)?;

    assert_eq!(research["referensi"].as_array().map(Vec::len), Some(3));
    assert_eq!(research["referensi"][0]["hook"], "milik produk");
    assert_eq!(research["pelajaran"].as_array().map(Vec::len), Some(3));

    Ok(())
}

#[laravel::test]
async fn the_guidance_follows_the_material(_app: Application) -> laravel::Result<()> {
    for (material_source, guidance) in [
        (MaterialSource::Sample, "Barangnya ada di tangan"),
        (MaterialSource::Purchased, "Barangnya ada di tangan"),
        (MaterialSource::SellerFootage, "memilih klip berizin"),
        (MaterialSource::None, "Barangnya belum ada"),
    ] {
        let product = create!(Product::factory() { material_source, permission_note: "Izin penjual" }).await?;
        let content = create!(Content::factory() { product: &product }).await?;

        assert!(
            prompt_for(&content, &product).await?.contains(guidance),
            "{material_source:?}"
        );
    }

    Ok(())
}
