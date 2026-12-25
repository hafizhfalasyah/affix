use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::http::handlers::products;
use crate::models::Product;

pub async fn store(mut product: Product) -> laravel::Result<Redirect> {
    update!(product {
        archived_at: laravel::now()
    })
    .await?;
    inertia::flash("notice", "Produk diarsipkan.")?;

    Ok(redirect!(products::edit, &product))
}

pub async fn destroy(mut product: Product) -> laravel::Result<Redirect> {
    update!(product {
        archived_at: None::<Timestamp>
    })
    .await?;
    inertia::flash("notice", "Produk dikembalikan ke daftar.")?;

    Ok(redirect!(products::edit, &product))
}
