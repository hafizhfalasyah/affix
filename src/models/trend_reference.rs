use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Product;

#[model]
pub struct TrendReference {
    pub id: u64,
    pub product_id: Option<u64>,
    pub url: String,
    pub hook_note: String,
    pub format_note: String,
    pub why_it_works: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Option<Product>>,
}

#[factory(TrendReference)]
pub struct TrendReferenceFactory;

impl TrendReferenceFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TrendReference> {
        create!(TrendReference {
            url: fake.url(),
            hook_note: fake.sentence(),
            format_note: fake.sentence(),
            why_it_works: fake.sentence(),
        })
    }
}
