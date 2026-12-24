use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;

use crate::models::{
    Content, ContentFormat, HookType, MaterialSource, Objective, Product, ProductFacts, ScoreBreakdown, TrendReference,
};

/// Isi database lokal dengan data contoh.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if !laravel::config().app.env.is_local() {
        return Err(laravel::Error::msg("Data contoh hanya untuk lingkungan lokal."));
    }

    samples().await
}

/// Two products, three references, and four ideas, added only while there are no products.
pub async fn samples() -> laravel::Result<()> {
    if Product::query().exists().await? {
        return Err(laravel::Error::msg("Sudah ada produk. Data contoh tidak ditambahkan."));
    }

    let shirt = create!(Product {
        name: "Kaos polos hitam (contoh)",
        category: "Kaos",
        url: "https://example.com/produk/kaos-polos-hitam",
        shop_name: "Toko Contoh",
        price_idr: 89_000,
        commission_percent: Decimal::from(10),
        rating: "4.8".parse::<Decimal>()?,
        sold_count: 12_000,
        facts: (ProductFacts {
            colors: vec!["Hitam".into(), "Putih".into()],
            materials: vec!["Katun".into()],
            sizes: vec!["M".into(), "L".into(), "XL".into()],
            features: vec!["Kerah rib".into()],
            size_chart: None,
        }),
        material_source: MaterialSource::Sample,
    })
    .await?;

    let trousers = create!(Product {
        name: "Celana chino krem (contoh)",
        category: "Celana",
        url: "https://example.com/produk/celana-chino-krem",
        shop_name: "Toko Contoh",
        price_idr: 159_000,
        commission_percent: Decimal::from(8),
        sold_count: 850,
        facts: (ProductFacts {
            colors: vec!["Krem".into()],
            materials: vec!["Katun twill".into()],
            sizes: vec!["30".into(), "32".into(), "34".into()],
            features: vec!["Saku belakang berkancing".into()],
            size_chart: None,
        }),
    })
    .await?;

    create!([
        TrendReference {
            product: &shirt,
            url: "https://example.com/referensi/tes-kerah",
            hook_note: "Kerah ditarik di detik pertama",
            format_note: "Tiga tes singkat, satu gambar per tes",
            why_it_works: "Bukti terlihat sebelum ada penjelasan",
        },
        TrendReference {
            product: &trousers,
            url: "https://example.com/referensi/satu-celana-tiga-gaya",
            hook_note: "Pertanyaan tentang celana untuk kerja dan jalan",
            format_note: "Satu celana, tiga atasan",
            why_it_works: "Penonton membayangkan isi lemarinya sendiri",
        },
        TrendReference {
            url: "https://example.com/referensi/salah-pilih-ukuran",
            hook_note: "Kesalahan umum saat memilih ukuran",
            format_note: "Salah dan benar ditampilkan berdampingan",
            why_it_works: "Masalahnya sering dialami",
        },
    ])
    .await?;

    create!([
        Content {
            product: &shirt,
            title: "Tiga tes sebelum beli kaos hitam",
            angle: "Kerah, ketebalan, dan jatuhnya diuji langsung",
            rationale: "Pembeli ragu pada kualitas kaos murah",
            objective: Objective::Sales,
            format: ContentFormat::ProductTest,
            hook_type: HookType::Question,
            score: 75,
            score_breakdown: (score(10, 25, 25, 15, "Tarikan kerah mudah terlihat")),
        },
        Content {
            product: &shirt,
            title: "Cara pilih ukuran kaos tanpa mencoba",
            angle: "Ukur kaos lama, lalu cocokkan dengan tabel ukuran",
            rationale: "Salah ukuran adalah alasan umum batal membeli",
            objective: Objective::Trust,
            format: ContentFormat::SizeGuide,
            hook_type: HookType::Mistake,
            score: 72,
            score_breakdown: (score(10, 25, 25, 12, "Meteran di atas kaos cukup jelas")),
        },
        Content {
            product: &trousers,
            title: "Satu celana chino untuk tiga acara",
            angle: "Kerja, jalan, dan kondangan dengan satu celana",
            rationale: "Menunjukkan celana dipakai lebih sering",
            objective: Objective::Reach,
            format: ContentFormat::OutfitIdeas,
            hook_type: HookType::Demonstration,
            score: 46,
            score_breakdown: (score(18, 10, 0, 18, "Pergantian atasan memberi gerakan")),
        },
        Content {
            product: &trousers,
            title: "Celana chino atau jeans untuk kerja?",
            angle: "Bandingkan jatuh kain dan kerapian setelah duduk",
            rationale: "Pertanyaan yang sering muncul sebelum membeli",
            objective: Objective::Sales,
            format: ContentFormat::Comparison,
            hook_type: HookType::Question,
            score: 42,
            score_breakdown: (score(18, 10, 0, 14, "Perbedaan kusut terlihat dari dekat")),
        },
    ])
    .await?;

    Ok(())
}

fn score(commission: i16, demand: i16, material: i16, visual: i16, visual_reason: &str) -> ScoreBreakdown {
    ScoreBreakdown {
        commission,
        demand,
        material,
        visual,
        visual_reason: visual_reason.into(),
    }
}
