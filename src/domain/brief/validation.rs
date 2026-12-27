use serde::Serialize;

use crate::domain::brief::payload::{BriefPayload, Scene};
use crate::models::Product;

const MAX_TEXT: usize = 500;
const MAX_ITEMS: usize = 20;
const MAX_CAPTION: usize = 150;
const MAX_SCREEN_WORDS: usize = 8;
const FIRST_SCENE_END: i16 = 3;

/// One broken rule: the payload path it belongs to, and what to do about it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Problem {
    pub field: String,
    pub message: String,
}

/// Check generated, pasted, and edited briefs alike. An empty list means the brief may become active.
pub fn problems(payload: &BriefPayload, product: &Product, target_duration_sec: i16) -> Vec<Problem> {
    let mut report = Report(Vec::new());

    if payload.schema_version != 1 {
        report.add("schema_version", "Versi format brief harus 1.");
    }

    let summary = &payload.summary;
    report.text("summary.goal", "Tujuan", &summary.goal);
    report.text("summary.audience", "Penonton", &summary.audience);
    report.text("summary.key_message", "Pesan utama", &summary.key_message);

    if summary.duration_sec != target_duration_sec {
        report.add(
            "summary.duration_sec",
            format!(
                "Durasi di ringkasan {} detik, seharusnya {target_duration_sec} detik.",
                summary.duration_sec
            ),
        );
    }

    if payload.hooks.len() != 3 {
        report.add("hooks", format!("Hook harus 3, sekarang {}.", payload.hooks.len()));
    }
    for (index, hook) in payload.hooks.iter().enumerate() {
        let number = index + 1;
        report.text(
            format!("hooks.{index}.text"),
            format!("Hook {number}: teks"),
            &hook.text,
        );
        report.text(
            format!("hooks.{index}.visual"),
            format!("Hook {number}: gambar"),
            &hook.visual,
        );
    }
    if payload.chosen_hook > 2 {
        report.add("chosen_hook", "Pilih salah satu dari 3 hook.");
    }

    let preparation = &payload.preparation;
    report.list("preparation.items", "Barang", &preparation.items, 1, MAX_ITEMS);
    report.list(
        "preparation.phone_setup",
        "Pengaturan HP",
        &preparation.phone_setup,
        1,
        MAX_ITEMS,
    );
    report.text("preparation.location", "Lokasi dan cahaya", &preparation.location);
    report.list(
        "preparation.face_safety",
        "Cara menjaga wajah",
        &preparation.face_safety,
        2,
        MAX_ITEMS,
    );

    report.scenes(&payload.scenes, target_duration_sec);
    report.list("editing_steps", "Langkah edit", &payload.editing_steps, 6, MAX_ITEMS);

    let publishing = &payload.publishing;
    let caption_length = publishing.caption.chars().count();
    if caption_length > MAX_CAPTION {
        report.add(
            "publishing.caption",
            format!("Caption {caption_length} karakter, maksimal {MAX_CAPTION}."),
        );
    } else {
        report.text("publishing.caption", "Caption", &publishing.caption);
    }
    report.list("publishing.hashtags", "Tagar", &publishing.hashtags, 3, 5);
    for (index, hashtag) in publishing.hashtags.iter().enumerate() {
        let is_hashtag = hashtag.strip_prefix('#').is_some_and(|word| !word.is_empty());
        let is_blank = hashtag.trim().is_empty();
        if !is_blank && (!is_hashtag || hashtag.contains(char::is_whitespace)) {
            report.add(
                format!("publishing.hashtags.{index}"),
                format!("Tagar {} harus diawali # dan tanpa spasi.", index + 1),
            );
        }
    }
    report.text("publishing.suggested_slot", "Jadwal", &publishing.suggested_slot);
    report.text(
        "publishing.cart_product",
        "Produk di keranjang",
        &publishing.cart_product,
    );
    report.list("publishing.steps", "Langkah upload", &publishing.steps, 5, MAX_ITEMS);

    if payload.claims_used.is_empty() && payload.warnings.is_empty() {
        report.add("claims_used", "Isi paling sedikit satu klaim atau satu peringatan.");
    }
    report.count("claims_used", "Klaim", payload.claims_used.len(), 0, MAX_ITEMS);
    for (index, claim) in payload.claims_used.iter().enumerate() {
        let number = index + 1;
        report.text(
            format!("claims_used.{index}.claim"),
            format!("Klaim {number}"),
            &claim.claim,
        );

        if !claim.source.is_filled(product) {
            report.add(
                format!("claims_used.{index}.source"),
                format!("Klaim {number}: {} belum diisi di data produk.", claim.source.label()),
            );
        }
    }
    report.list("warnings", "Peringatan", &payload.warnings, 0, MAX_ITEMS);

    report.0
}

struct Report(Vec<Problem>);

impl Report {
    fn add(&mut self, field: impl Into<String>, message: impl Into<String>) {
        self.0.push(Problem {
            field: field.into(),
            message: message.into(),
        });
    }

    fn text(&mut self, field: impl Into<String>, name: impl AsRef<str>, text: &str) {
        let name = name.as_ref();

        if text.trim().is_empty() {
            self.add(field, format!("{name} wajib diisi."));
        } else if text.chars().count() > MAX_TEXT {
            self.add(field, format!("{name} maksimal {MAX_TEXT} karakter."));
        }
    }

    fn count(&mut self, field: &str, name: &str, count: usize, min: usize, max: usize) {
        if count < min {
            self.add(field, format!("{name} paling sedikit {min}, sekarang {count}."));
        } else if count > max {
            self.add(field, format!("{name} paling banyak {max}, sekarang {count}."));
        }
    }

    fn list(&mut self, field: &str, name: &str, items: &[String], min: usize, max: usize) {
        self.count(field, name, items.len(), min, max);

        for (index, item) in items.iter().enumerate() {
            self.text(format!("{field}.{index}"), format!("{name} nomor {}", index + 1), item);
        }
    }

    fn scenes(&mut self, scenes: &[Scene], target_duration_sec: i16) {
        self.count("scenes", "Adegan", scenes.len(), 3, 8);

        let mut previous_end = 0;

        for (index, scene) in scenes.iter().enumerate() {
            let number = index + 1;
            let field = |name: &str| format!("scenes.{index}.{name}");
            let name = |name: &str| format!("Adegan {number}: {name}");

            if usize::try_from(scene.no) != Ok(number) {
                self.add(field("no"), name(&format!("nomornya tertulis {}.", scene.no)));
            }
            if scene.start_sec != previous_end {
                self.add(
                    field("start_sec"),
                    name(&format!(
                        "mulai di detik {}, seharusnya detik {previous_end}.",
                        scene.start_sec
                    )),
                );
            }
            previous_end = scene.end_sec;

            let seconds = i32::from(scene.end_sec) - i32::from(scene.start_sec);
            if seconds <= 0 {
                self.add(field("end_sec"), name("waktu selesai harus setelah waktu mulai."));
            } else if index == 0 && scene.end_sec > FIRST_SCENE_END {
                self.add(
                    field("end_sec"),
                    name(&format!("harus selesai paling lambat di detik {FIRST_SCENE_END}.")),
                );
            }

            self.text(field("shot"), name("posisi kamera"), &scene.shot);
            self.text(field("action"), name("gerakan"), &scene.action);
            self.text(field("on_screen_text"), name("teks layar"), &scene.on_screen_text);
            self.text(field("narration"), name("narasi"), &scene.narration);
            self.text(field("tip"), name("tips"), &scene.tip);
            self.text(field("backup"), name("cadangan"), &scene.backup);

            let screen_words = scene.on_screen_text.split_whitespace().count();
            if screen_words > MAX_SCREEN_WORDS {
                self.add(
                    field("on_screen_text"),
                    name(&format!("teks layar {screen_words} kata, maksimal {MAX_SCREEN_WORDS}.")),
                );
            }

            // 2.5 words per second, rounded up...
            let max_words = usize::try_from((seconds * 5 + 1) / 2).unwrap_or(0);
            let words = scene.narration.split_whitespace().count();
            if seconds > 0 && words > max_words {
                self.add(
                    field("narration"),
                    name(&format!(
                        "narasi {words} kata, maksimal {max_words} untuk {seconds} detik."
                    )),
                );
            }
        }

        if let Some(last) = scenes.len().checked_sub(1)
            && previous_end != target_duration_sec
        {
            self.add(
                format!("scenes.{last}.end_sec"),
                format!(
                    "Adegan {}: selesai di detik {previous_end}, padahal video harus tepat {target_duration_sec} detik.",
                    last + 1
                ),
            );
        }
    }
}
