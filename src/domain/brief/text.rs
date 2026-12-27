use serde::Serialize;

use crate::domain::brief::payload::{BriefPayload, Scene};

/// One of the seven parts of a brief as plain text.
pub struct Section {
    pub title: &'static str,
    pub body: String,
}

/// What the owner can copy.
#[derive(Serialize)]
pub struct CopyText {
    narration: String,
    caption: String,
    full: String,
}

impl CopyText {
    pub fn new(payload: &BriefPayload, material_warning: Option<&str>) -> Self {
        Self {
            narration: payload
                .scenes
                .iter()
                .map(|scene| scene.narration.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
            caption: caption(payload),
            full: sections(payload, material_warning)
                .iter()
                .map(|section| format!("{}\n{}", section.title.to_uppercase(), section.body))
                .collect::<Vec<_>>()
                .join("\n\n"),
        }
    }
}

pub fn sections(payload: &BriefPayload, material_warning: Option<&str>) -> Vec<Section> {
    let summary = &payload.summary;
    let preparation = &payload.preparation;
    let publishing = &payload.publishing;
    let hooks = payload.hooks.iter().enumerate().map(|(index, hook)| {
        let chosen = if index == usize::from(payload.chosen_hook) {
            " (dipakai)"
        } else {
            ""
        };

        format!("{}. {}{chosen}\n   Gambar: {}", index + 1, hook.text, hook.visual)
    });
    let claims = payload
        .claims_used
        .iter()
        .map(|claim| format!("- {} (sumber: {})", claim.claim, claim.source.label()));
    let warnings = material_warning
        .into_iter()
        .chain(payload.warnings.iter().map(String::as_str))
        .map(|warning| format!("- Peringatan: {warning}"));

    vec![
        Section {
            title: "Ringkasan",
            body: format!(
                "Tujuan: {}\nPenonton: {}\nPesan utama: {}\nDurasi: {} detik",
                summary.goal, summary.audience, summary.key_message, summary.duration_sec
            ),
        },
        Section {
            title: "Hook",
            body: hooks.collect::<Vec<_>>().join("\n"),
        },
        Section {
            title: "Persiapan",
            body: format!(
                "Barang:\n{}\nPengaturan HP:\n{}\nLokasi dan cahaya: {}\nJaga wajah:\n{}",
                bullets(&preparation.items),
                bullets(&preparation.phone_setup),
                preparation.location,
                bullets(&preparation.face_safety)
            ),
        },
        Section {
            title: "Adegan",
            body: payload.scenes.iter().map(scene).collect::<Vec<_>>().join("\n\n"),
        },
        Section {
            title: "Langkah edit",
            body: numbered(&payload.editing_steps),
        },
        Section {
            title: "Upload",
            body: format!(
                "Caption:\n{}\nJadwal: {}\nProduk di keranjang: {}\nLangkah:\n{}",
                caption(payload),
                publishing.suggested_slot,
                publishing.cart_product,
                numbered(&publishing.steps)
            ),
        },
        Section {
            title: "Klaim dan peringatan",
            body: claims.chain(warnings).collect::<Vec<_>>().join("\n"),
        },
    ]
}

fn scene(scene: &Scene) -> String {
    format!(
        "Adegan {}, detik {}–{}\nKamera: {}\nGerakan: {}\nTeks layar: {}\nNarasi: {}\nTips: {}\nCadangan: {}",
        scene.no,
        scene.start_sec,
        scene.end_sec,
        scene.shot,
        scene.action,
        scene.on_screen_text,
        scene.narration,
        scene.tip,
        scene.backup
    )
}

fn caption(payload: &BriefPayload) -> String {
    format!(
        "{}\n{}",
        payload.publishing.caption,
        payload.publishing.hashtags.join(" ")
    )
}

fn bullets(items: &[String]) -> String {
    items
        .iter()
        .map(|item| format!("- {item}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn numbered(items: &[String]) -> String {
    items
        .iter()
        .enumerate()
        .map(|(index, item)| format!("{}. {item}", index + 1))
        .collect::<Vec<_>>()
        .join("\n")
}
