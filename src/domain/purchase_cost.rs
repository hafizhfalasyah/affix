use laravel::db;
use laravel::model::{create, update};

use crate::models::{Cost, CostKind, Product};

/// The purchase cost the product form owns: the oldest one of the product.
pub async fn find(product_id: u64) -> laravel::Result<Option<Cost>> {
    Cost::query()
        .filter(Cost::product_id.eq(product_id))
        .filter(Cost::kind.eq(CostKind::ProductPurchase))
        .order_by(Cost::id.asc())
        .first()
        .await
}

/// Record what the product cost, once. Saving it again corrects the amount and keeps the date.
pub async fn record(product_id: u64, amount_idr: i64) -> laravel::Result<()> {
    db::transaction(async |_| {
        // Two saves at once would both find no cost...
        Product::find_locked(product_id).await?;

        if let Some(mut cost) = find(product_id).await? {
            update!(cost { amount_idr }).await?;
        } else {
            create!(Cost {
                product_id,
                kind: CostKind::ProductPurchase,
                amount_idr,
                incurred_on: laravel::now().in_tz("Asia/Jakarta")?.date(),
            })
            .await?;
        }

        Ok(())
    })
    .await
}
