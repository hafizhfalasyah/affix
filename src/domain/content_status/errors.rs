use laravel::errors::Status;

use crate::domain::content_status::ActionKind;
use crate::models::ContentStatus;

/// Why a transition was refused, in words the owner can act on.
#[derive(Debug, PartialEq, thiserror::Error, Status)]
pub enum TransitionError {
    #[error("Aksi ini tidak tersedia untuk konten berstatus {}.", from.label())]
    #[status(409)]
    NotAllowed { from: ContentStatus, action: ActionKind },

    #[error("Produk konten ini sudah diarsipkan.")]
    #[status(422)]
    ProductArchived,

    #[error("Mode AI belum diaktifkan.")]
    #[status(422)]
    AiDisabled,

    #[error("Isi alasannya dulu.")]
    #[status(422)]
    ReasonMissing,

    #[error("Isi catatan revisi dulu.")]
    #[status(422)]
    RevisionNoteMissing,

    #[error("Belum ada brief aktif untuk mode konten ini.")]
    #[status(422)]
    BriefMissing,

    #[error("Brief aktif tidak memenuhi aturan. Sunting briefnya atau buat ulang.")]
    #[status(422)]
    BriefInvalid,

    #[error("Bahan produk belum ada. Tentukan sumber bahannya di halaman produk.")]
    #[status(422)]
    MaterialMissing,

    #[error("Perkiraan biaya AI belum ada.")]
    #[status(422)]
    EstimateMissing,

    #[error("Perkiraan biaya melebihi sisa batas AI bulan ini.")]
    #[status(422)]
    OverBudget,

    #[error("Pilih mode yang berbeda dari mode sekarang.")]
    #[status(422)]
    SameMode,

    #[error("Video final belum diunggah.")]
    #[status(422)]
    FinalVideoMissing,

    #[error("Waktu tayang harus di masa depan.")]
    #[status(422)]
    PlannedAtNotFuture,

    #[error("Checklist belum lengkap: {}.", .0.join("; "))]
    #[status(422)]
    ChecksMissing(Vec<&'static str>),

    #[error("Checklist sudah berubah. Muat ulang halaman, lalu centang lagi.")]
    #[status(422)]
    UnknownCheck,

    #[error("Videonya sudah diganti, jadi centang tadi tidak disimpan. Periksa video yang baru, lalu centang lagi.")]
    #[status(409)]
    VideoReplaced,

    #[error(
        "Tautan harus berbentuk https://www.tiktok.com/@nama/video/angka. Buka videonya di browser, lalu salin alamat dari bilah alamat."
    )]
    #[status(422)]
    InvalidLink,

    #[error("Waktu tayang tidak boleh di masa depan.")]
    #[status(422)]
    PublishedAtInFuture,

    #[error("Waktu tayang tidak boleh sebelum konten ini dibuat. Periksa tanggal dan tahunnya.")]
    #[status(422)]
    PublishedAtBeforeContent,

    #[error("Video TikTok ini sudah dipakai konten lain.")]
    #[status(422)]
    LinkUsed,

    #[error("Video belum tayang selama 7 hari.")]
    #[status(422)]
    TooEarly,

    #[error("Angka performa belum diisi.")]
    #[status(422)]
    MetricsMissing,

    #[error("Isi pelajaran dari video ini dulu.")]
    #[status(422)]
    LessonMissing,
}
