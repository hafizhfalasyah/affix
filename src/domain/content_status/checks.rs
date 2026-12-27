use laravel::db::{self, col, values};

use crate::domain::content_status::{ActionKind, TransitionError};
use crate::models::{Content, ContentStatus, MediaFile, MediaKind};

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

pub async fn ticked_checks(content_id: u64) -> laravel::Result<Vec<String>> {
    db::table("content_checks")
        .filter(col("content_id").eq(content_id))
        .pluck("check_key")
        .await
}

/// Replace the ticks of a content in Review. A check that stays ticked keeps its time. `video_id` is the video
/// the owner checked, because ticks from an old tab must not approve a newer one.
pub async fn save_checks(content_id: u64, video_id: u64, keys: &[String]) -> laravel::Result<()> {
    db::transaction(async |_| {
        let content = Content::find_locked(content_id).await?;

        if content.status != ContentStatus::Review {
            return Err(TransitionError::NotAllowed {
                from: content.status,
                action: ActionKind::Schedule,
            }
            .into());
        }

        let video = content
            .media_files()
            .filter(MediaFile::kind.eq(MediaKind::FinalVideo))
            .filter(MediaFile::is_current.eq(true))
            .first()
            .await?;

        if video.is_none_or(|video| video.id != video_id) {
            return Err(TransitionError::VideoReplaced.into());
        }

        if !keys
            .iter()
            .all(|key| required_checks(content.uses_ai_media).any(|check| check.key == key))
        {
            return Err(TransitionError::UnknownCheck.into());
        }

        db::table("content_checks")
            .filter(col("content_id").eq(content_id))
            .filter(col("check_key").is_not_in(keys))
            .delete()
            .await?;

        for key in keys {
            db::table("content_checks")
                .insert_or_ignore(values! { content_id: content_id, check_key: key })
                .await?;
        }

        Ok(())
    })
    .await
}
