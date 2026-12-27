//! What the agents have in common: the only list of what the AI service may know. Google may keep what it
//! receives, so links, the shop, the permission note, costs, and commission stay out.

pub mod brief_agent;
pub mod idea_agent;

use serde_json::{Value, json};

use crate::models::{Evaluation, Product, TrendReference};

fn product_data(product: &Product) -> Value {
    json!({
        "nama": product.name,
        "kategori": product.category,
        "harga_rupiah": product.price_idr,
        "penilaian": product.rating,
        "jumlah_terjual": product.sold_count,
        "fakta": {
            "warna": product.facts.colors,
            "bahan": product.facts.materials,
            "ukuran": product.facts.sizes,
            "fitur": product.facts.features,
            "tabel_ukuran": product.facts.size_chart,
        },
        "catatan_pembeli": product.buyer_notes,
        "sumber_bahan": product.material_source.label(),
    })
}

/// The product's own references first, then the general ones.
async fn references(product: &Product, limit: u64) -> laravel::Result<Vec<Value>> {
    let references = TrendReference::query()
        .filter(TrendReference::product_id.eq(product.id) | TrendReference::product_id.is_null())
        .order_by(TrendReference::product_id.asc())
        .order_by(TrendReference::id.desc())
        .limit(limit)
        .get()
        .await?;

    Ok(references
        .iter()
        .map(|reference| {
            json!({
                "hook": reference.hook_note,
                "format": reference.format_note,
                "alasan_berhasil": reference.why_it_works,
            })
        })
        .collect())
}

/// The newest lessons from evaluated videos.
async fn lessons(limit: u64) -> laravel::Result<Vec<String>> {
    let evaluations = Evaluation::query()
        .order_by(Evaluation::id.desc())
        .limit(limit)
        .get()
        .await?;

    Ok(evaluations.into_iter().map(|evaluation| evaluation.lesson).collect())
}
