use app::models::{Content, Product, TrendReference};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn sample_data_is_added_to_an_empty_database(_app: Application) -> laravel::Result<()> {
    seeders::samples().await?;

    assert_eq!(Product::query().count().await?, 2);
    assert_eq!(TrendReference::query().count().await?, 3);

    let ideas = Content::query().get().await?;

    assert_eq!(ideas.len(), 4);

    for idea in ideas {
        let parts = &idea.score_breakdown;

        assert_eq!(
            idea.score,
            parts.commission + parts.demand + parts.material + parts.visual,
            "{}",
            idea.title
        );
    }

    Ok(())
}

#[laravel::test]
async fn sample_data_never_joins_existing_products(_app: Application) -> laravel::Result<()> {
    Product::factory().create().await?;

    let error = seeders::samples().await.expect_err("the seeder ran");

    assert!(error.to_string().contains("Sudah ada produk"), "{error}");
    assert_eq!(Product::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn sample_data_is_refused_outside_the_local_environment(_app: Application) -> laravel::Result<()> {
    let error = seeders::database().await.expect_err("the seeder ran");

    assert!(error.to_string().contains("lingkungan lokal"), "{error}");
    assert_eq!(Product::query().count().await?, 0);

    Ok(())
}
