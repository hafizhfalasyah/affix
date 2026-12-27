use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::validation::invalid;

use crate::http::handlers::products;
use crate::models::{MediaFile, MediaKind, Product};
use crate::services::media_storage::{self, StoredFile};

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
    let added = form.photos.len();
    let product_id = product.id;

    media_storage::store(form.photos, move |photos| add(product_id, photos)).await?;
    inertia::flash("notice", format!("{added} foto ditambahkan."))?;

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

async fn add(product_id: u64, photos: Vec<StoredFile>) -> laravel::Result<()> {
    let product = Product::find_locked(product_id).await?;
    let stored = product
        .media_files()
        .filter(MediaFile::kind.eq(MediaKind::ProductPhoto))
        .count()
        .await?;

    if usize::try_from(stored)? + photos.len() > MAX_PHOTOS {
        invalid!(photos => format!("Produk ini sudah punya {stored} foto. Maksimal {MAX_PHOTOS} foto."));
    }

    for photo in photos {
        create!(MediaFile {
            product: &product,
            kind: MediaKind::ProductPhoto,
            path: photo.path,
            original_name: photo.name,
            mime: photo.mime,
            size_bytes: photo.size_bytes,
        })
        .await?;
    }

    Ok(())
}

/// Other media of the same table are not reachable through these routes.
fn product_photo(file: MediaFile) -> laravel::Result<MediaFile> {
    if file.kind == MediaKind::ProductPhoto {
        Ok(file)
    } else {
        Err(laravel::abort(404))
    }
}
