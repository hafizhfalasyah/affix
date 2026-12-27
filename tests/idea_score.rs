use app::domain::idea_score::score;
use app::models::{MaterialSource, Product};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

/// A product whose commission is `commission_idr`, with the given demand.
async fn product(commission_idr: i64, sold_count: Option<i32>, rating: Option<&str>) -> laravel::Result<Product> {
    create!(Product::factory() {
        price_idr: commission_idr * 10,
        commission_percent: Decimal::from(10),
        sold_count,
        rating: rating.map(str::parse::<Decimal>).transpose()?,
    })
    .await
}

#[laravel::test]
async fn commission_points_follow_their_tiers(_app: Application) -> laravel::Result<()> {
    for (commission_idr, points) in [
        (20_000, 25),
        (19_999, 18),
        (10_000, 18),
        (9_999, 10),
        (5_000, 10),
        (4_999, 4),
    ] {
        let product = product(commission_idr, None, None).await?;
        let (_, breakdown) = score(&product, 0, String::new());

        assert_eq!(breakdown.commission, points, "for Rp{commission_idr}");
    }

    Ok(())
}

#[laravel::test]
async fn units_sold_follow_their_tiers_and_a_low_rating_costs_points(_app: Application) -> laravel::Result<()> {
    for (sold_count, rating, points) in [
        (Some(10_000), None, 25),
        (Some(9_999), None, 18),
        (Some(1_000), None, 18),
        (Some(999), None, 10),
        (Some(100), None, 10),
        (Some(99), None, 4),
        (Some(0), None, 4),
        (None, None, 4),
        (Some(10_000), Some("4.5"), 25),
        (Some(10_000), Some("4.4"), 17),
        (Some(1_000), Some("4.4"), 10),
        (Some(100), Some("4.4"), 2),
        (Some(99), Some("4.4"), 0),
        (None, Some("4.4"), 0),
        (None, Some("4.5"), 4),
    ] {
        let product = product(5_000, sold_count, rating).await?;
        let (_, breakdown) = score(&product, 0, String::new());

        assert_eq!(breakdown.demand, points, "for {sold_count:?} sold, rated {rating:?}");
    }

    Ok(())
}

#[laravel::test]
async fn material_points_follow_the_source(_app: Application) -> laravel::Result<()> {
    for (material_source, points) in [
        (MaterialSource::Purchased, 25),
        (MaterialSource::Sample, 25),
        (MaterialSource::SellerFootage, 18),
        (MaterialSource::None, 0),
    ] {
        let product = create!(Product::factory() { material_source, permission_note: "Izin lewat chat" }).await?;
        let (_, breakdown) = score(&product, 0, String::new());

        assert_eq!(breakdown.material, points, "for {material_source:?}");
    }

    Ok(())
}

#[laravel::test]
async fn the_score_is_the_sum_of_its_parts(_app: Application) -> laravel::Result<()> {
    let product = product(10_000, Some(100), None).await?;

    let (total, breakdown) = score(&product, 21, "Tarikan mudah terlihat".into());

    assert_eq!(total, 18 + 10 + 21);
    assert_eq!(breakdown.visual, 21);
    assert_eq!(breakdown.visual_reason, "Tarikan mudah terlihat");

    Ok(())
}
