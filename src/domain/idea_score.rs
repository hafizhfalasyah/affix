//! How promising an idea is, from 0 to 100. The thresholds are initial assumptions and live only here.

use laravel::numeric::Decimal;

use crate::models::{MaterialSource, Product, ScoreBreakdown};

/// The least a value must be, and the points it then earns.
const COMMISSION_TIERS: [(i64, i16); 3] = [(20_000, 25), (10_000, 18), (5_000, 10)];
const UNITS_SOLD_TIERS: [(i64, i16); 3] = [(10_000, 25), (1_000, 18), (100, 10)];
const POINTS_BELOW_TIERS: i16 = 4;

const GOOD_RATING_IN_TENTHS: i64 = 45;
const LOW_RATING_PENALTY: i16 = 8;

/// Score an idea with its product's data. Only `visual` and its reason come from the AI.
pub fn score(product: &Product, visual: i16, visual_reason: String) -> (i16, ScoreBreakdown) {
    let commission = points(product.commission_per_order(), COMMISSION_TIERS);
    let demand = demand(product);
    let material = match product.material_source {
        MaterialSource::Purchased | MaterialSource::Sample => 25,
        MaterialSource::SellerFootage => 18,
        MaterialSource::None => 0,
    };

    (
        commission + demand + material + visual,
        ScoreBreakdown {
            commission,
            demand,
            material,
            visual,
            visual_reason,
        },
    )
}

/// A product without a rating is not a badly rated one, so only a known low rating costs points.
fn demand(product: &Product) -> i16 {
    let units_sold = product
        .sold_count
        .map_or(POINTS_BELOW_TIERS, |sold| points(i64::from(sold), UNITS_SOLD_TIERS));
    let is_badly_rated = product
        .rating
        .as_ref()
        .is_some_and(|rating| Decimal::from(10) * rating < Decimal::from(GOOD_RATING_IN_TENTHS));

    if is_badly_rated {
        (units_sold - LOW_RATING_PENALTY).max(0)
    } else {
        units_sold
    }
}

fn points(value: i64, tiers: [(i64, i16); 3]) -> i16 {
    tiers
        .into_iter()
        .find(|(least, _)| value >= *least)
        .map_or(POINTS_BELOW_TIERS, |(_, points)| points)
}
