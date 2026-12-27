use laravel::ai::Schema;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::Product;

/// The content of a brief, stored in `briefs.payload`. Only types are fixed here; `validation.rs` holds the rules.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Schema)]
pub struct BriefPayload {
    /// Selalu 1.
    pub schema_version: u8,
    pub summary: Summary,
    /// Tepat 3 pilihan pembuka.
    pub hooks: Vec<Hook>,
    /// Urutan hook yang dipakai di adegan 1: 0, 1, atau 2.
    pub chosen_hook: u8,
    pub preparation: Preparation,
    /// 3 sampai 8 adegan, berurutan tanpa jeda.
    pub scenes: Vec<Scene>,
    /// Langkah edit di CapCut, berurutan.
    pub editing_steps: Vec<String>,
    pub publishing: Publishing,
    pub claims_used: Vec<Claim>,
    /// Hal yang tidak boleh disebut atau perlu diperhatikan.
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Schema)]
pub struct Summary {
    pub goal: String,
    pub audience: String,
    pub key_message: String,
    pub duration_sec: i16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Schema)]
pub struct Hook {
    /// Kalimat yang diucapkan dan tampil di layar.
    pub text: String,
    /// Yang dilakukan tangan atau barang di depan kamera.
    pub visual: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Schema)]
pub struct Preparation {
    pub items: Vec<String>,
    pub phone_setup: Vec<String>,
    /// Lokasi dan arah cahaya.
    pub location: String,
    /// Cara menjaga wajah tidak terlihat.
    pub face_safety: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Schema)]
pub struct Scene {
    /// Nomor adegan, mulai dari 1.
    pub no: i16,
    pub start_sec: i16,
    pub end_sec: i16,
    /// Jarak dan posisi kamera.
    pub shot: String,
    pub action: String,
    pub on_screen_text: String,
    pub narration: String,
    pub tip: String,
    /// Cara lain jika adegan ini sulit direkam.
    pub backup: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Schema)]
pub struct Publishing {
    pub caption: String,
    /// Setiap tagar diawali #.
    pub hashtags: Vec<String>,
    /// Contoh: Kamis 19.00 WIB.
    pub suggested_slot: String,
    pub cart_product: String,
    /// Langkah unggah dan memasang produk di TikTok Studio.
    pub steps: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Schema)]
pub struct Claim {
    pub claim: String,
    pub source: ClaimSource,
}

/// The product value that proves a claim.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, Schema)]
pub enum ClaimSource {
    /// Warna.
    #[serde(rename = "facts.colors")]
    Colors,
    /// Bahan.
    #[serde(rename = "facts.materials")]
    Materials,
    /// Ukuran.
    #[serde(rename = "facts.sizes")]
    Sizes,
    /// Fitur.
    #[serde(rename = "facts.features")]
    Features,
    /// Tabel ukuran.
    #[serde(rename = "facts.size_chart")]
    SizeChart,
    /// Harga.
    #[serde(rename = "price_idr")]
    Price,
    /// Penilaian.
    #[serde(rename = "rating")]
    Rating,
}

impl ClaimSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Colors => "Warna",
            Self::Materials => "Bahan kain",
            Self::Sizes => "Ukuran",
            Self::Features => "Fitur",
            Self::SizeChart => "Tabel ukuran",
            Self::Price => "Harga",
            Self::Rating => "Penilaian",
        }
    }

    pub fn is_filled(self, product: &Product) -> bool {
        let facts = &product.facts;

        match self {
            Self::Colors => !facts.colors.is_empty(),
            Self::Materials => !facts.materials.is_empty(),
            Self::Sizes => !facts.sizes.is_empty(),
            Self::Features => !facts.features.is_empty(),
            Self::SizeChart => facts
                .size_chart
                .as_deref()
                .is_some_and(|chart| !chart.trim().is_empty()),
            // The database refuses a product without a price...
            Self::Price => true,
            Self::Rating => product.rating.is_some(),
        }
    }

    /// The sources a claim about this product may name.
    pub fn filled(product: &Product) -> impl Iterator<Item = Self> {
        Self::VARIANTS
            .iter()
            .copied()
            .filter(|source| source.is_filled(product))
    }
}
