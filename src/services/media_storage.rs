//! Owner media on the private disk, at `media/<year>/<uuid>.<ext>`.

use std::sync::Arc;

use laravel::http::UploadedFile;
use laravel::{db, storage, str, task};

/// An upload copied to the disk. `mime` comes from its bytes, `name` from the owner's computer.
pub struct StoredFile {
    pub path: String,
    pub name: String,
    pub mime: String,
    pub size_bytes: i64,
}

/// Store every file and run `save` in one transaction, or keep neither a file nor a row.
///
/// A browser that disconnects or a request that times out drops the handler at any point, so the work runs in
/// its own task. It keeps the files only while the request still waits for them.
pub async fn store<T, F, S>(files: Vec<UploadedFile>, save: S) -> laravel::Result<T>
where
    T: Send + 'static,
    F: Future<Output = laravel::Result<T>> + Send,
    S: FnOnce(Vec<StoredFile>) -> F + Send + 'static,
{
    let request = Arc::new(());
    let waiting = Arc::downgrade(&request);

    task::spawn(async move {
        let mut paths = Vec::with_capacity(files.len());
        let result = async {
            let stored = copy(&files, &mut paths).await?;

            db::transaction(async |_| {
                let saved = save(stored).await?;

                if waiting.strong_count() == 0 {
                    return Err(laravel::Error::msg("The upload was stopped before it was saved."));
                }

                Ok(saved)
            })
            .await
        }
        .await;

        if result.is_err() {
            delete(&paths).await;
        }

        result
    })
    .await?
}

/// Copy the files to the disk. `paths` also names the ones copied before an error.
async fn copy(files: &[UploadedFile], paths: &mut Vec<String>) -> laravel::Result<Vec<StoredFile>> {
    let directory = format!("media/{}", laravel::now().in_tz("Asia/Jakarta")?.year());
    let mut stored = Vec::with_capacity(files.len());

    for file in files {
        let (Some(extension), Some(mime)) = (file.extension(), file.content_type()) else {
            return Err(laravel::Error::msg("The type of an uploaded file is unknown."));
        };
        let name = format!("{}.{extension}", str::uuid());

        // Named before the copy, because an interrupted copy may leave a part of the file...
        paths.push(format!("{directory}/{name}"));
        stored.push(StoredFile {
            path: file.store_as(&directory, name).await?,
            name: file.client_name().to_owned(),
            mime: mime.to_owned(),
            size_bytes: i64::try_from(file.size())?,
        });
    }

    Ok(stored)
}

/// Delete files whose rows are gone. A file that stays behind is logged, not shown to the owner.
pub async fn delete(paths: &[String]) {
    for path in paths {
        if let Err(error) = storage::delete(path).await {
            laravel::report(error);
        }
    }
}
