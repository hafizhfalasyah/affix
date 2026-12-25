use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::validation::invalid;

use crate::http::handlers::products;
use crate::models::{MediaFile, MediaKind, Product};
use crate::services::media_storage;

const MAX_PHOTOS: usize = 8;

#[laravel::input]
#[validate(authenticated)]
pub struct NewPhotos {
    #[validate(
        required,
        max_items(8),
        each(mimes("jpg", "png", "webp"), max_kilobytes(10240)).label("photo"),
        label = "photo"
    )]
    photos: Vec<UploadedFile>,
}

pub async fn store(product: Product, Valid(form): Valid<NewPhotos>) -> laravel::Result<Redirect> {
    let paths = media_storage::store(&form.photos).await?;

    if let Err(error) = add(product.id, &form.photos, &paths).await {
        media_storage::delete(&paths).await;

        return Err(error);
    }

    inertia::flash("notice", format!("{} foto ditambahkan.", paths.len()))?;

    Ok(redirect!(products::edit, &product))
}

pub async fn show(photo: MediaFile) -> laravel::Result<FileResponse> {
    let photo = product_photo(photo)?;

    Ok(storage::response(&photo.path)?
        .name(photo.original_name)
        .content_type(photo.mime))
}

pub async fn destroy(photo: MediaFile) -> laravel::Result<Redirect> {
    let photo = product_photo(photo)?;
    let path = photo.path.clone();

    photo.delete().await?;
    media_storage::delete(&[path]).await;
    inertia::flash("notice", "Foto dihapus.")?;

    Ok(Redirect::back())
}

async fn add(product_id: u64, photos: &[UploadedFile], paths: &[String]) -> laravel::Result<()> {
    db::transaction(async |_| {
        let product = Product::find_locked(product_id).await?;
        let stored = product
            .media_files()
            .filter(MediaFile::kind.eq(MediaKind::ProductPhoto))
            .count()
            .await?;

        if usize::try_from(stored)? + photos.len() > MAX_PHOTOS {
            invalid!(photos => format!("Produk ini sudah punya {stored} foto. Maksimal {MAX_PHOTOS} foto."));
        }

        for (photo, path) in photos.iter().zip(paths) {
            create!(MediaFile {
                product: &product,
                kind: MediaKind::ProductPhoto,
                path,
                original_name: photo.client_name(),
                mime: photo.content_type().or_abort(422)?,
                size_bytes: i64::try_from(photo.size())?,
            })
            .await?;
        }

        Ok(())
    })
    .await
}

/// Other media of the same table are not reachable through these routes.
fn product_photo(file: MediaFile) -> laravel::Result<MediaFile> {
    if file.kind == MediaKind::ProductPhoto {
        Ok(file)
    } else {
        Err(laravel::abort(404))
    }
}
