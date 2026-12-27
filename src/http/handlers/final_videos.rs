use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::domain::content_status::{ActionKind, TransitionError};
use crate::http::handlers::{beside_field, contents};
use crate::models::{Content, ContentStatus, MediaFile, MediaKind};
use crate::services::media_storage::{self, StoredFile};

#[laravel::input]
#[validate(authenticated)]
pub struct NewFinalVideo {
    #[validate(
        required,
        mimes("mp4", "mov"),
        max_kilobytes(512_000).message("The :attribute field must not be greater than 500 MB."),
        label = "video"
    )]
    video: UploadedFile,
}

pub async fn store(content: Content, Valid(form): Valid<NewFinalVideo>) -> laravel::Result<Redirect> {
    let content_id = content.id;

    media_storage::store(vec![form.video], move |videos| replace(content_id, videos))
        .await
        .map_err(|error| beside_field("video", error))?;
    inertia::flash("notice", "Video final disimpan.")?;

    Ok(redirect!(contents::show, &content))
}

pub async fn show(video: MediaFile) -> laravel::Result<FileResponse> {
    // Other media of the same table are not reachable through this route...
    if video.kind != MediaKind::FinalVideo {
        return Err(laravel::abort(404));
    }

    Ok(storage::response(&video.path)?
        .name(video.original_name)
        .content_type(video.mime))
}

/// Make the upload the current video. The earlier ones stay on the disk.
async fn replace(content_id: u64, videos: Vec<StoredFile>) -> laravel::Result<()> {
    let content = Content::find_locked(content_id).await?;

    // The checklist in Review was ticked for the current video, so a new one needs a revision first...
    if content.status != ContentStatus::Producing {
        return Err(TransitionError::NotAllowed {
            from: content.status,
            action: ActionKind::SubmitForReview,
        }
        .into());
    }

    update!(content
        .media_files()
        .filter(MediaFile::kind.eq(MediaKind::FinalVideo))
        .filter(MediaFile::is_current.eq(true)) {
        is_current: false,
    })
    .await?;

    for video in videos {
        create!(MediaFile {
            content: &content,
            kind: MediaKind::FinalVideo,
            path: video.path,
            original_name: video.name,
            mime: video.mime,
            size_bytes: video.size_bytes,
        })
        .await?;
    }

    Ok(())
}
