use app::models::User;
use laravel::config::filesystems::{DiskConfig, LocalDisk};
use laravel::testing::prelude::*;

fn app_with_public_host() -> Application {
    app::testing::configure().with_env("SERVER_HOST", "0.0.0.0").create()
}

#[laravel::test]
async fn every_route_except_sign_in_requires_the_owner(app: Application) {
    let public: Vec<_> = app
        .routes()
        .iter()
        .filter(|route| !route.middleware.iter().any(|name| name.ends_with("::Authenticate")))
        .map(|route| route.uri.as_str())
        .collect();

    // The framework always registers its resume route, which only accepts URLs signed with the app key...
    assert_eq!(public, ["/sign-in", "/sign-in", "/_workflow/resume"]);
}

#[laravel::test]
async fn the_workflow_resume_route_rejects_unsigned_requests(app: Application) {
    let url = "/_workflow/resume?workflow_token=apa-saja&workflow_value=true";

    app.get(url).await.assert_forbidden();
    app.post(url).await.assert_forbidden();
}

#[laravel::test]
async fn guests_are_redirected_to_sign_in(app: Application) {
    app.get("/").await.assert_redirect_to("/sign-in");
    app.post("/sign-out").await.assert_redirect_to("/sign-in");
    app.get("/tidak-ada").await.assert_redirect_to("/sign-in");

    for url in [
        "/products",
        "/products/create",
        "/products/1/edit",
        "/product-photos/1",
        "/trend-references",
        "/trend-references/create",
        "/trend-references/1/edit",
        "/ideas",
        "/contents",
        "/contents/1",
        "/final-videos/1",
        "/calendar",
        "/contents/1/briefs/create",
        "/briefs/1",
        "/briefs/1/edit",
        "/settings",
    ] {
        app.get(url).await.assert_redirect_to("/sign-in");
    }
    for url in [
        "/products",
        "/products/1/archive",
        "/products/1/photos",
        "/trend-references",
        "/ideas",
        "/contents/1/selection",
        "/contents/1/rejection",
        "/contents/1/production",
        "/contents/1/review",
        "/contents/1/revisions",
        "/contents/1/schedule",
        "/contents/1/schedule-cancellations",
        "/contents/1/publication",
        "/contents/1/archive",
        "/contents/1/final-videos",
        "/contents/1/brief-requests",
        "/contents/1/briefs",
        "/briefs/1/telegram-deliveries",
        "/telegram-chat-searches",
        "/telegram-tests",
        "/ai-tests",
        "/ai-requests/1/retry",
        "/ai-requests/1/paste",
    ] {
        app.post(url).await.assert_redirect_to("/sign-in");
    }
    for url in [
        "/products/1",
        "/products/1/archive",
        "/product-photos/1",
        "/trend-references/1",
        "/contents/1/rejection",
    ] {
        app.delete(url).await.assert_redirect_to("/sign-in");
    }
    for url in [
        "/products/1",
        "/trend-references/1",
        "/contents/1/hook",
        "/contents/1/mode",
        "/contents/1/checks",
        "/telegram-chat",
    ] {
        app.put(url).await.assert_redirect_to("/sign-in");
    }
}

#[laravel::test]
async fn stored_files_are_not_served_outside_the_routes(app: Application) {
    // Mounted disks bypass `Authenticate` and never appear in `app.routes()`...
    for (name, disk) in &app.config().filesystems.disks {
        assert!(
            matches!(disk, DiskConfig::Local(LocalDisk { mount: None, .. })),
            "the `{name}` disk is reachable without a route"
        );
    }

    app.get("/storage/video.mp4").await.assert_redirect_to("/sign-in");
    app.get("/storage/private/local/video.mp4")
        .await
        .assert_redirect_to("/sign-in");
}

#[laravel::test]
async fn the_owner_sees_the_error_page_for_an_unknown_url(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.get("/tidak-ada")
        .acting_as(&owner)
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error");

    Ok(())
}

#[laravel::test(app = app_with_public_host)]
async fn the_server_ignores_a_public_host(app: Application) {
    assert_eq!(app.config().server.host, "127.0.0.1");
}
