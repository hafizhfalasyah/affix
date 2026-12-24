/// A statement the owner confirms before a video is scheduled.
#[derive(Debug)]
pub struct Check {
    pub key: &'static str,
    pub text: &'static str,
}

const AI_LABEL: &str = "ai_label";

const CHECKS: [Check; 8] = [
    Check {
        key: "product_match",
        text: "Warna, bahan, dan potongan di video sama dengan halaman produk",
    },
    Check {
        key: "claims_match",
        text: "Semua klaim dan harga sesuai halaman produk",
    },
    Check {
        key: "no_face",
        text: "Tidak ada wajah asli, termasuk di pantulan",
    },
    Check {
        key: "hook_visible",
        text: "Hook terlihat dan terbaca dalam 3 detik pertama",
    },
    Check {
        key: "original",
        text: "Rekaman milik sendiri atau sudah berizin, tanpa watermark",
    },
    Check {
        key: "music_allowed",
        text: "Musik diizinkan untuk konten komersial",
    },
    Check {
        key: AI_LABEL,
        text: "Label AI akan diaktifkan",
    },
    Check {
        key: "cart_ready",
        text: "Produk yang benar siap dipasang di keranjang",
    },
];

pub fn required_checks(uses_ai_media: bool) -> impl Iterator<Item = &'static Check> {
    CHECKS
        .iter()
        .filter(move |check| uses_ai_media || check.key != AI_LABEL)
}
