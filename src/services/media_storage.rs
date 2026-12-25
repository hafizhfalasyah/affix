//! Owner media on the private disk, at `media/<year>/<uuid>.<ext>`.

use laravel::http::UploadedFile;
use laravel::{storage, str};

/// Store every file and return their paths in order, or store none.
pub async fn store(files: &[UploadedFile]) -> laravel::Result<Vec<String>> {
    let directory = format!("media/{}", laravel::now().in_tz("Asia/Jakarta")?.year());
    let mut paths = Vec::with_capacity(files.len());

    for file in files {
        let Some(extension) = file.extension() else {
            delete(&paths).await;

            return Err(laravel::Error::msg("The type of an uploaded file is unknown."));
        };

        match file.store_as(&directory, format!("{}.{extension}", str::uuid())).await {
            Ok(path) => paths.push(path),
            Err(error) => {
                delete(&paths).await;

                return Err(error);
            }
        }
    }

    Ok(paths)
}

/// Delete files whose rows are gone. A file that stays behind is logged, not shown to the owner.
pub async fn delete(paths: &[String]) {
    for path in paths {
        if let Err(error) = storage::delete(path).await {
            laravel::report(error);
        }
    }
}
