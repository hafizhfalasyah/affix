use app::http::handlers::home;
use app::models::User;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const FAILED: &str = "Email atau kata sandi salah.";

async fn sign_in(app: &Application, email: &str, password: &str) -> TestResponse {
    app.post("/sign-in")
        .from("/sign-in")
        .form([("email", email), ("password", password)])
        .await
}

#[laravel::test]
async fn the_owner_signs_in_and_returns_to_the_intended_page(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let guest = app.get("/?dari=tautan").await;

    app.post("/sign-in")
        .with_cookies_from(&guest)
        .form([("email", owner.email.to_uppercase().as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/?dari=tautan")
        .assert_authenticated_as(&owner);

    Ok(())
}

#[laravel::test]
async fn an_unknown_url_does_not_replace_the_intended_page(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let guest = app.get("/?dari=tautan").await;

    app.get("/.well-known/appspecific/com.chrome.devtools.json")
        .with_cookies_from(&guest)
        .await
        .assert_redirect_to("/sign-in");

    app.post("/sign-in")
        .with_cookies_from(&guest)
        .form([("email", owner.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/?dari=tautan");

    Ok(())
}

#[laravel::test]
async fn a_signed_in_owner_skips_the_sign_in_page(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.get("/sign-in")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Sessions/Create");
    app.get("/sign-in")
        .acting_as(&owner)
        .await
        .assert_redirect_to_route(home::index, ());

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_and_an_unknown_email_fail_the_same_way(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    for (email, password) in [(owner.email.as_str(), "salah"), ("asing@example.com", "password")] {
        let response = sign_in(&app, email, password).await;

        response
            .assert_redirect_back_with_errors(&["email"])
            .assert_valid(&["password"])
            .assert_session_missing_input("password")
            .assert_guest();
        assert_eq!(response.session("errors.default.email"), Some(&json!([FAILED])));
    }

    Ok(())
}

#[laravel::test]
async fn missing_input_is_explained_in_indonesian(app: Application) {
    sign_in(&app, "", "")
        .await
        .assert_invalid_messages(&[("email", "Email wajib diisi."), ("password", "Kata sandi wajib diisi.")]);
}

#[laravel::test]
async fn the_sixth_attempt_within_a_minute_is_blocked(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.freeze_time();

    for _ in 0..5 {
        sign_in(&app, &owner.email, "salah")
            .await
            .assert_invalid_messages(&[("email", FAILED)]);
    }

    sign_in(&app, &owner.email, "password")
        .await
        .assert_invalid_messages(&[("email", "Terlalu banyak percobaan masuk.")])
        .assert_guest();

    app.travel(1.minute());

    sign_in(&app, &owner.email, "password")
        .await
        .assert_authenticated_as(&owner);

    Ok(())
}

#[laravel::test]
async fn signing_in_replaces_the_session(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let cookie = app.config().session.cookie.clone();
    let guest = app.get("/sign-in").await;

    let signed_in = app
        .post("/sign-in")
        .with_cookies_from(&guest)
        .form([("email", owner.email.as_str()), ("password", "password")])
        .await;

    assert!(guest.cookie(&cookie).is_some());
    assert_ne!(guest.cookie(&cookie), signed_in.cookie(&cookie));

    app.get("/").with_cookies_from(&signed_in).await.assert_ok();
    app.get("/")
        .with_cookies_from(&guest)
        .await
        .assert_redirect_to("/sign-in");

    Ok(())
}

#[laravel::test]
async fn signing_out_ends_the_session(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let signed_in = sign_in(&app, &owner.email, "password").await;

    app.post("/sign-out")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/sign-in")
        .assert_guest();

    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/sign-in");

    Ok(())
}
