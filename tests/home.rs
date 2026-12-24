use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn home_shares_only_the_name_of_the_owner(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.get("/")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home/Index")
        .equals("owner", json!({ "name": owner.name }));

    Ok(())
}

#[laravel::test]
async fn guests_receive_no_owner(app: Application) {
    app.get("/sign-in")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Sessions/Create")
        .equals("owner", json!(null));
}
