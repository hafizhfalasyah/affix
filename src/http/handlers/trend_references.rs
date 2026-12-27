use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Product, TrendReference};

#[laravel::input(fills = TrendReference)]
#[validate(authenticated)]
pub struct TrendReferenceForm {
    #[validate(
        required,
        max_length(2048),
        url("https").message("The :attribute field must be an https link."),
        label = "link"
    )]
    url: String,
    #[validate(required, max_length(1000), label = "hook note")]
    hook_note: String,
    #[validate(required, max_length(1000), label = "format note")]
    format_note: String,
    #[validate(required, max_length(1000), label = "reason it works")]
    why_it_works: String,
    #[validate(exists(Product::id), label = "product")]
    product_id: Option<u64>,
}

#[derive(Serialize)]
struct ReferenceRow {
    id: u64,
    hook_note: String,
    format_note: String,
    product_name: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let references = TrendReference::query()
        .with(TrendReference::product)
        .order_by(TrendReference::id.desc())
        .paginate(20)
        .await?
        .map(|reference| ReferenceRow {
            id: reference.id,
            product_name: reference.product.as_ref().map(|product| product.name.clone()),
            hook_note: reference.hook_note,
            format_note: reference.format_note,
        });

    Ok(inertia::render("TrendReferences/Index", props! { references }))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "TrendReferences/Create",
        props! { product_options => Product::options(None).await? },
    ))
}

pub async fn store(Valid(form): Valid<TrendReferenceForm>) -> laravel::Result<Redirect> {
    create!(TrendReference { ..form }).await?;
    inertia::flash("notice", "Catatan disimpan.")?;

    Ok(redirect!(index))
}

pub async fn edit(trend_reference: TrendReference) -> laravel::Result<Page> {
    let product_options = Product::options(trend_reference.product_id).await?;

    Ok(inertia::render(
        "TrendReferences/Edit",
        props! { reference => trend_reference, product_options },
    ))
}

pub async fn update(
    mut trend_reference: TrendReference,
    Valid(form): Valid<TrendReferenceForm>,
) -> laravel::Result<Redirect> {
    update!(trend_reference { ..form }).await?;
    inertia::flash("notice", "Catatan disimpan.")?;

    Ok(redirect!(index))
}

pub async fn destroy(trend_reference: TrendReference) -> laravel::Result<Redirect> {
    trend_reference.delete().await?;
    inertia::flash("notice", "Catatan dihapus.")?;

    Ok(redirect!(index))
}
