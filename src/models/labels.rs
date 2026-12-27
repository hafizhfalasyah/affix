//! Indonesian text for every enum the owner sees.

use crate::models::{
    AiFailure, AiPurpose, AiRequestStatus, BriefSource, ContentFormat, ContentStatus, CostKind, Diagnosis, HookType,
    MaterialSource, MediaKind, MetricSource, Mode, Objective, Verdict,
};

impl MaterialSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Belum ada",
            Self::Sample => "Sampel",
            Self::Purchased => "Dibeli",
            Self::SellerFootage => "Rekaman penjual",
        }
    }
}

impl Objective {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sales => "Penjualan",
            Self::Reach => "Jangkauan",
            Self::Trust => "Kepercayaan",
        }
    }
}

impl ContentFormat {
    pub fn label(self) -> &'static str {
        match self {
            Self::ProductTest => "Tes produk",
            Self::OutfitIdeas => "Ide outfit",
            Self::Comparison => "Perbandingan",
            Self::DetailReview => "Ulasan detail",
            Self::ProblemSolution => "Masalah dan solusi",
            Self::SizeGuide => "Panduan ukuran",
        }
    }
}

impl HookType {
    pub fn label(self) -> &'static str {
        match self {
            Self::Question => "Pertanyaan",
            Self::BoldClaim => "Klaim berani",
            Self::Demonstration => "Demonstrasi",
            Self::Mistake => "Kesalahan umum",
            Self::Price => "Harga",
            Self::BeforeAfter => "Sebelum dan sesudah",
        }
    }
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Manual => "Manual",
            Self::Ai => "AI",
        }
    }
}

impl ContentStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idea => "Ide",
            Self::Rejected => "Ditolak",
            Self::Selected => "Terpilih",
            Self::Briefed => "Brief siap",
            Self::Producing => "Produksi",
            Self::Review => "Review",
            Self::Scheduled => "Terjadwal",
            Self::Published => "Tayang",
            Self::Evaluated => "Dievaluasi",
            Self::Archived => "Diarsipkan",
        }
    }
}

impl BriefSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ai => "Dibuat AI",
            Self::Pasted => "Ditempel",
            Self::Edited => "Disunting",
        }
    }
}

impl MediaKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::ProductPhoto => "Foto produk",
            Self::RawClip => "Klip mentah",
            Self::FinalVideo => "Video final",
            Self::AiImage => "Gambar AI",
            Self::AiClip => "Klip AI",
            Self::Audio => "Audio",
        }
    }
}

impl AiPurpose {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ideas => "Ide",
            Self::Brief => "Brief",
            Self::Test => "Uji sambungan",
        }
    }
}

impl AiRequestStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Menunggu",
            Self::Succeeded => "Berhasil",
            Self::Failed => "Gagal",
            Self::Pasted => "Ditempel",
        }
    }
}

impl AiFailure {
    /// What happened and what to do next.
    pub fn message(self) -> &'static str {
        match self {
            Self::MissingKey => {
                "Kunci Gemini belum ada. Isi AI_PROVIDER=gemini dan GEMINI_API_KEY di berkas .env, lalu jalankan ulang laravel dev."
            }
            Self::Quota => {
                "Kuota gratis Gemini habis. Periksa sisa kuotanya di AI Studio, atau tunggu sampai kuota terisi lagi."
            }
            Self::Overloaded => "Layanan Gemini sedang sibuk. Coba lagi beberapa menit lagi.",
            Self::Timeout => "Gemini terlalu lama tidak menjawab. Coba lagi beberapa menit lagi.",
            Self::Unreachable => "Gemini tidak bisa dihubungi. Periksa sambungan internet, lalu coba lagi.",
            Self::Rejected => "Gemini menolak permintaan ini. Periksa GEMINI_API_KEY di berkas .env, lalu coba lagi.",
            Self::InvalidOutput => "Jawaban Gemini tidak sesuai format, juga setelah diminta ulang. Coba lagi.",
            Self::Interrupted => "Permintaan terhenti sebelum selesai. Pastikan laravel dev berjalan, lalu coba lagi.",
            Self::Unknown => "Permintaan gagal karena sebab yang tidak dikenali. Coba lagi.",
        }
    }
}

impl MetricSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Api => "TikTok",
            Self::Manual => "Manual",
        }
    }
}

impl CostKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::ProductPurchase => "Pembelian produk",
            Self::AiVideo => "Video AI",
            Self::AiText => "Teks AI",
            Self::Tool => "Alat",
            Self::Other => "Lainnya",
        }
    }
}

impl Diagnosis {
    pub fn label(self) -> &'static str {
        match self {
            Self::InsufficientData => "Data belum cukup",
            Self::Hook => "Hook",
            Self::CallToAction => "Ajakan bertindak",
            Self::Product => "Produk",
            Self::Healthy => "Sehat",
        }
    }
}

impl Verdict {
    pub fn label(self) -> &'static str {
        match self {
            Self::Repeat => "Ulangi",
            Self::Improve => "Perbaiki",
            Self::Stop => "Hentikan",
        }
    }
}
