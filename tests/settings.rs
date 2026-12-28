use app::jobs::RunAiRequest;
use app::models::{AiFailure, AiPurpose, AiRequest, AiRequestStatus, User};
use laravel::http::client;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_owner_tests_the_connection(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let http = client::fake().with(
        "*/interactions",
        json!({
            "status": "completed",
            "steps": [{ "type": "model_output", "content": [{ "type": "text", "text": "siap" }] }],
        }),
    );

    app.get("/settings")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/Index")
        .equals("ai_ready", true)
        .equals("sent_today", 0)
        .equals("ai_request", json!(null));

    app.post("/ai-tests")
        .acting_as(&owner)
        .from("/settings")
        .await
        .assert_redirect_to("/settings");

    http.assert_sent_count(1);
    app.get("/settings")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("sent_today", 1)
        .equals("ai_request.purpose_label", "Uji sambungan")
        .equals("ai_request.status", "succeeded")
        .equals("ai_request.can_retry", false)
        .equals("ai_request.copy_text", json!(null))
        .missing("ai_request.prompt")
        .missing("ai_request.response");

    Ok(())
}

#[laravel::test]
async fn a_second_test_is_refused_while_the_first_runs(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let queue = queue::fake();
    let test = async || app.post("/ai-tests").acting_as(&owner).from("/settings").await;

    test().await.assert_redirect_to("/settings");
    test()
        .await
        .assert_invalid_messages(&[("ai_test", "Permintaan yang sama masih berjalan. Tunggu sampai selesai.")]);

    queue.assert_pushed_times::<RunAiRequest>(1);

    Ok(())
}

#[laravel::test]
async fn a_running_idea_request_leaves_the_connection_test_alone(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    create!(AiRequest::factory() {
        purpose: AiPurpose::Test,
        product_id: None,
        status: AiRequestStatus::Failed,
        error: AiFailure::Timeout,
    })
    .await?;
    AiRequest::factory().create().await?;

    app.get("/settings")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("ai_request.purpose_label", "Uji sambungan")
        .equals("ai_request.status", "failed")
        .equals("ai_request.message", AiFailure::Timeout.message())
        .equals("ai_request.can_retry", false)
        .equals("ai_request.copy_text", json!(null));

    Ok(())
}

fn app_without_a_key() -> Application {
    app::testing::configure().with_env("GEMINI_API_KEY", "").create()
}

#[laravel::test(app = app_without_a_key)]
async fn the_screen_works_without_a_key(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.get("/settings")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("ai_ready", false)
        .equals("telegram", "no_token")
        .equals("sent_today", 0)
        .equals("ai_request", json!(null));

    Ok(())
}
