use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::ai::agents::idea_agent;
use crate::domain::ai_requests::{self, AiRequestView};
use crate::http::handlers::beside_field;
use crate::models::{AiPurpose, AiRequest, Content, ContentStatus, Product, ProductOption};

#[laravel::query]
pub struct Filters {
    product: Option<u64>,
    #[default]
    rejected: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct IdeaRequest {
    #[validate(
        required,
        exists(Product::id, filter = Product::archived_at.is_null()),
        label = "product"
    )]
    product_id: u64,
}

#[derive(Serialize)]
struct IdeaRow {
    id: u64,
    title: String,
    angle: String,
    score: i16,
    product_name: String,
    format_label: &'static str,
    hook_type_label: &'static str,
    similar_title: Option<String>,
}

/// Ideas of archived products stay out, because they cannot be picked.
pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let rejected = filters.rejected;
    let product = match filters.product {
        Some(id) => Some(
            Product::query()
                .filter(Product::archived_at.is_null())
                .find_or_fail(id)
                .await?,
        ),
        None => None,
    };
    let mut contents = Content::query()
        .filter(Content::status.eq(if rejected {
            ContentStatus::Rejected
        } else {
            ContentStatus::Idea
        }))
        .has_where(Content::product, Product::archived_at.is_null());
    let mut requests = AiRequest::query()
        .filter(AiRequest::purpose.eq(AiPurpose::Ideas))
        .has_where(AiRequest::product, Product::archived_at.is_null());

    if let Some(product) = &product {
        contents = contents.filter(Content::product_id.eq(product.id));
        requests = requests.filter(AiRequest::product_id.eq(product.id));
    }

    let ideas = contents
        .with((Content::product, Content::similar_to))
        .order_by(Content::score.desc())
        .order_by(Content::id.desc())
        .paginate(20)
        .await?
        .with_query_string()
        .map(|content| IdeaRow {
            id: content.id,
            score: content.score,
            product_name: content.product.name.clone(),
            format_label: content.format.label(),
            hook_type_label: content.hook_type.label(),
            similar_title: content.similar_to.as_ref().map(|similar| similar.title.clone()),
            title: content.title,
            angle: content.angle,
        });
    let newest = requests
        .with(AiRequest::product)
        .order_by(AiRequest::id.desc())
        .first()
        .await?;

    Ok(inertia::render(
        "Ideas/Index",
        props! {
            ideas,
            rejected,
            product_options => Product::options(product.as_ref().map(|product| product.id)).await?,
            product => product.as_ref().map(ProductOption::from),
            ai_request => newest.as_ref().map(AiRequestView::from),
            ai_request_product => newest
                .as_ref()
                .and_then(|request| request.product.as_ref())
                .map(ProductOption::from),
        },
    ))
}

pub async fn store(Valid(form): Valid<IdeaRequest>) -> laravel::Result<Redirect> {
    let product = Product::find_or_fail(form.product_id).await?;
    let prompt = idea_agent::prompt_for(&product).await?;

    ai_requests::start(AiPurpose::Ideas, Some(product.id), None, &prompt)
        .await
        .map_err(|error| beside_field("product_id", error))?;

    Ok(redirect!(index).with_query([("product", product.id)]))
}
