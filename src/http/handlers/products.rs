use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::{DatabaseRules, Rule, Rules, invalid};
use serde::Serialize;

use crate::domain::{ideas, purchase_cost};
use crate::models::{MaterialSource, MediaFile, MediaKind, Product, ProductFacts};
use crate::services::media_storage;

#[laravel::query]
pub struct Filters {
    #[default]
    archived: bool,
}

#[laravel::input(fills = Product)]
#[validate(authenticated, rules = Self::rules)]
pub struct ProductForm {
    #[validate(required, max_length(200))]
    name: String,
    #[validate(required, max_length(60))]
    category: String,
    #[validate(
        required,
        max_length(2048),
        url("https").message("The :attribute field must be an https link."),
        label = "link"
    )]
    url: String,
    #[validate(max_length(120), label = "shop name")]
    shop_name: Option<String>,
    #[validate(
        required,
        min_value(1),
        max_value(1_000_000_000).message("The :attribute field must not be greater than one billion rupiah."),
        label = "price"
    )]
    price_idr: i64,
    #[validate(
        required,
        between(0, 100),
        decimal(0, 2).message("The :attribute field must not have more than 2 decimal places."),
        invalid = "The :attribute field must be a number.",
        label = "commission"
    )]
    commission_percent: Decimal,
    #[validate(
        between(0, 5),
        decimal(0, 1).message("The :attribute field must not have more than 1 decimal place."),
        invalid = "The :attribute field must be a number."
    )]
    rating: Option<Decimal>,
    #[validate(min_value(0), label = "sold count")]
    sold_count: Option<i32>,
    facts: ProductFacts,
    #[validate(max_length(5000), label = "buyer notes")]
    buyer_notes: Option<String>,
    #[validate(required, label = "material source")]
    material_source: MaterialSource,
    #[validate(
        required_if(material_source, "seller_footage"),
        max_length(5000),
        label = "permission note"
    )]
    permission_note: Option<String>,
    #[fill(skip)]
    #[validate(
        required_if(material_source, "purchased"),
        min_value(1),
        max_value(1_000_000_000).message("The :attribute field must not be greater than one billion rupiah."),
        label = "purchase price"
    )]
    purchase_price_idr: Option<i64>,
}

impl ProductForm {
    /// The link is unique, but a product may keep its own.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let unique = Rule::unique(Product::url);
        let unique = if request.route("product").is_some() {
            unique.ignore_route::<Product>("product")
        } else {
            unique
        };

        Ok(rules.field("url", [Rule::from(unique)]))
    }

    fn permission_note(&self) -> Option<&str> {
        self.permission_note
            .as_deref()
            .filter(|_| self.material_source == MaterialSource::SellerFootage)
    }

    async fn record_purchase(&self, product_id: u64) -> laravel::Result<()> {
        match (self.material_source, self.purchase_price_idr) {
            (MaterialSource::Purchased, Some(amount_idr)) => purchase_cost::record(product_id, amount_idr).await,
            _ => Ok(()),
        }
    }
}

#[derive(Serialize)]
struct ProductRow {
    id: u64,
    name: String,
    category: String,
    price_idr: i64,
    commission_percent: Decimal,
    commission_idr: i64,
    material_label: &'static str,
    photo_id: Option<u64>,
}

#[derive(Serialize)]
struct Photo {
    id: u64,
    original_name: String,
}

#[derive(Serialize)]
struct MaterialOption {
    value: MaterialSource,
    label: &'static str,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let archived = filters.archived;
    let products = Product::query()
        .filter(if archived {
            Product::archived_at.is_not_null()
        } else {
            Product::archived_at.is_null()
        })
        .with(Product::media_files.query(|files| {
            files
                .filter(MediaFile::kind.eq(MediaKind::ProductPhoto))
                .order_by(MediaFile::id.asc())
                .limit(1)
        }))
        .order_by(Product::id.desc())
        .paginate(20)
        .await?
        .with_query_string()
        .map(|product| ProductRow {
            id: product.id,
            commission_idr: product.commission_per_order(),
            material_label: product.material_source.label(),
            photo_id: product.media_files.first().map(|photo| photo.id),
            name: product.name,
            category: product.category,
            price_idr: product.price_idr,
            commission_percent: product.commission_percent,
        });

    Ok(inertia::render("Products/Index", props! { products, archived }))
}

pub async fn create() -> Page {
    inertia::render("Products/Create", props! { material_options => material_options() })
}

pub async fn store(Valid(form): Valid<ProductForm>) -> laravel::Result<Redirect> {
    let product = db::transaction(async |_| {
        let product = create!(Product {
            permission_note: form.permission_note(),
            ..&form
        })
        .await?;

        form.record_purchase(product.id).await?;

        Ok(product)
    })
    .await?;

    inertia::flash("notice", "Produk disimpan. Sekarang tambahkan fotonya.")?;

    Ok(redirect!(edit, &product))
}

pub async fn edit(product: Product) -> laravel::Result<Page> {
    let photos: Vec<_> = product
        .media_files()
        .filter(MediaFile::kind.eq(MediaKind::ProductPhoto))
        .order_by(MediaFile::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|photo| Photo {
            id: photo.id,
            original_name: photo.original_name,
        })
        .collect();
    let purchase_price_idr = purchase_cost::find(product.id).await?.map(|cost| cost.amount_idr);
    let has_contents = product.contents().exists().await?;

    Ok(inertia::render(
        "Products/Edit",
        props! {
            product,
            purchase_price_idr,
            photos,
            has_contents,
            material_options => material_options(),
        },
    ))
}

pub async fn update(product: Product, Valid(form): Valid<ProductForm>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let mut product = Product::find_locked(product.id).await?;

        update!(product {
            permission_note: form.permission_note(),
            ..&form
        })
        .await?;

        form.record_purchase(product.id).await?;

        ideas::rescore(&product).await
    })
    .await?;

    inertia::flash("notice", "Produk disimpan.")?;

    Ok(redirect!(edit, &product))
}

pub async fn destroy(product: Product) -> laravel::Result<Redirect> {
    let paths = db::transaction(async |_| {
        let product = Product::find_locked(product.id).await?;

        if product.contents().exists().await? {
            invalid!(product => "Produk ini sudah punya ide atau konten, jadi tidak bisa dihapus. Arsipkan saja.");
        }

        let files = product.media_files().get().await?;

        product.delete().await?;

        Ok(files.into_iter().map(|file| file.path).collect::<Vec<_>>())
    })
    .await?;

    media_storage::delete(&paths).await;
    inertia::flash("notice", "Produk dihapus.")?;

    Ok(redirect!(index))
}

fn material_options() -> Vec<MaterialOption> {
    MaterialSource::VARIANTS
        .iter()
        .map(|source| MaterialOption {
            value: *source,
            label: source.label(),
        })
        .collect()
}
