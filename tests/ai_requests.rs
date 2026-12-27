use std::io::Write;
use std::net::{Shutdown, TcpListener};
use std::thread;
use std::time::Duration;

use app::domain::ai_requests::{self, AiRequestError};
use app::domain::brief::BriefError;
use app::jobs::RunAiRequest;
use app::models::{
    AiFailure, AiPurpose, AiRequest, AiRequestStatus, Brief, BriefSource, Content, ContentStatus, Mode, Product,
};
use app::testing::{blocks_another_connection, committing_app};
use laravel::db;
use laravel::foundation::ApplicationBuilder;
use laravel::http::client::{self, Client};
use laravel::model::{create, update};
use laravel::queue;
use laravel::task;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

const BALANCED: &str = "model-utama";
const CHEAPEST: &str = "model-hemat";
const GEMINI: &str = "*/interactions";

fn ideas(count: usize, visual_score: i64) -> Value {
    let idea = json!({
        "title": "Tiga tes kerah",
        "angle": "Kerah ditarik dan dicuci",
        "objective": "sales",
        "format": "product_test",
        "hook_type": "demonstration",
        "rationale": "Pembeli ragu pada kerah",
        "visual_score": visual_score,
        "visual_reason": "Tarikan mudah terlihat",
        "similar_to_id": null,
    });

    json!({ "ideas": vec![idea; count] })
}

/// An answer in the shape of the Gemini Interactions API.
fn answer(text: impl ToString) -> Value {
    json!({
        "status": "completed",
        "steps": [{ "type": "model_output", "content": [{ "type": "text", "text": text.to_string() }] }],
        "usage": { "total_input_tokens": 900, "total_output_tokens": 300 },
    })
}

async fn start_ideas(product: &Product) -> laravel::Result<AiRequest> {
    ai_requests::start(AiPurpose::Ideas, Some(product.id), None, "data produk").await
}

/// Run one idea request against the faked provider and return the stored row.
async fn run_ideas() -> laravel::Result<AiRequest> {
    let product = Product::factory().create().await?;
    let request = start_ideas(&product).await?;

    AiRequest::find_or_fail(request.id).await
}

fn models_called(http: &client::HttpFake) -> Vec<String> {
    http.sent()
        .iter()
        .map(|request| request.data()["model"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn refusal(result: laravel::Result<impl Sized>) -> AiRequestError {
    match result {
        Ok(_) => panic!("the request was accepted"),
        Err(error) => error
            .downcast_ref::<AiRequestError>()
            .cloned()
            .unwrap_or_else(|| panic!("unexpected error: {error}")),
    }
}

#[laravel::test]
async fn an_answer_is_stored_with_its_model_and_tokens(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(GEMINI, answer(ideas(5, 20)));

    let request = run_ideas().await?;

    assert_eq!(request.status, AiRequestStatus::Succeeded);
    assert_eq!(request.response, Some(ideas(5, 20)));
    assert_eq!(request.model.as_deref(), Some(BALANCED));
    assert_eq!((request.input_tokens, request.output_tokens), (Some(900), Some(300)));
    assert_eq!(request.error, None);
    assert_eq!(models_called(&http), [BALANCED]);

    Ok(())
}

#[laravel::test]
async fn a_full_or_busy_model_is_followed_by_the_cheapest(_app: Application) -> laravel::Result<()> {
    for status in [429, 503] {
        let http = client::fake().with(GEMINI, client::sequence().push(status).push(answer(ideas(5, 20))));

        let request = run_ideas().await?;

        assert_eq!(request.status, AiRequestStatus::Succeeded, "after {status}");
        assert_eq!(request.model.as_deref(), Some(CHEAPEST));
        assert_eq!(models_called(&http), [BALANCED, CHEAPEST]);
    }

    Ok(())
}

#[laravel::test]
async fn an_exhausted_quota_stops_after_two_calls(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(GEMINI, 429);

    let request = run_ideas().await?;

    assert_eq!(request.status, AiRequestStatus::Failed);
    assert_eq!(request.error, Some(AiFailure::Quota));
    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test]
async fn other_failures_are_not_tried_again(_app: Application) -> laravel::Result<()> {
    for (status, failure) in [
        (400, AiFailure::Rejected),
        (401, AiFailure::Rejected),
        (500, AiFailure::Overloaded),
    ] {
        let http = client::fake().with(GEMINI, status);

        let request = run_ideas().await?;

        assert_eq!(request.error, Some(failure), "after {status}");
        http.assert_sent_count(1);
    }

    let http = client::fake().with(GEMINI, client::failed_connection());

    assert_eq!(run_ideas().await?.error, Some(AiFailure::Unreachable));
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn an_answer_that_stays_invalid_is_refused(_app: Application) -> laravel::Result<()> {
    for invalid in [answer("Maaf, tidak bisa."), answer(ideas(4, 20)), answer(ideas(5, 26))] {
        let http = client::fake().with(GEMINI, invalid);

        let request = run_ideas().await?;

        assert_eq!(request.status, AiRequestStatus::Failed);
        assert_eq!(request.error, Some(AiFailure::InvalidOutput));
        assert_eq!(request.response, None);
        // The framework asks once more with the validation errors...
        http.assert_sent_count(2);
    }

    Ok(())
}

/// A provider on a local port that ignores its first calls and answers the next one after a delay.
fn provider(ignored: usize, delay: Duration, text: String) -> ApplicationBuilder {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let address = listener.local_addr().expect("the listener has an address");

    thread::spawn(move || {
        let _open: Vec<_> = listener.incoming().take(ignored).collect();
        let (mut connection, _) = listener.accept().expect("a connection");
        let body = answer(text).to_string();

        thread::sleep(delay);
        write!(
            connection,
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
            body.len()
        )
        .expect("the client still waits");
        // Closing with an unread request would reset the connection before the answer is read...
        let _ = connection.shutdown(Shutdown::Write);
        let _ = std::io::copy(&mut connection, &mut std::io::sink());
    });

    app::testing::configure().with_env("GEMINI_URL", format!("http://{address}"))
}

/// Give up on a model after a second instead of two minutes.
fn impatient(app: ApplicationBuilder) -> Application {
    app.with_services(|app| {
        app.instance(Client::new().before_sending(|request| request.timeout(1.second())));
    })
    .create()
}

fn app_with_a_silent_model() -> Application {
    impatient(provider(1, Duration::ZERO, ideas(5, 20).to_string()))
}

#[laravel::test(app = app_with_a_silent_model)]
async fn a_model_that_never_answers_is_followed_by_the_cheapest(_app: Application) -> laravel::Result<()> {
    let request = run_ideas().await?;

    assert_eq!(request.error, None);
    assert_eq!(request.status, AiRequestStatus::Succeeded);
    assert_eq!(request.model.as_deref(), Some(CHEAPEST));

    Ok(())
}

fn app_with_a_silent_provider() -> Application {
    impatient(provider(2, Duration::ZERO, ideas(5, 20).to_string()))
}

#[laravel::test(app = app_with_a_silent_provider)]
async fn a_provider_that_never_answers_is_a_timeout(_app: Application) -> laravel::Result<()> {
    let request = run_ideas().await?;

    assert_eq!(request.status, AiRequestStatus::Failed);
    assert_eq!(request.error, Some(AiFailure::Timeout));
    assert_eq!(request.model.as_deref(), Some(CHEAPEST));

    Ok(())
}

fn app_with_a_slow_provider() -> Application {
    // Longer than the 30 seconds the HTTP client waits by default...
    provider(0, Duration::from_secs(31), "siap".to_owned()).create()
}

#[laravel::test(app = app_with_a_slow_provider)]
async fn a_slow_answer_is_waited_for(_app: Application) -> laravel::Result<()> {
    let request = ai_requests::start(AiPurpose::Test, None, None, "uji").await?;
    let request = AiRequest::find_or_fail(request.id).await?;

    assert_eq!(request.error, None);
    assert_eq!(request.status, AiRequestStatus::Succeeded);

    Ok(())
}

#[laravel::test]
async fn a_target_has_one_running_request(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let content = create!(Content::factory() { status: ContentStatus::Selected, mode: Mode::Manual }).await?;
    let product = Product::find_or_fail(content.product_id).await?;
    let other = Product::factory().create().await?;
    let test = || ai_requests::start(AiPurpose::Test, None, None, "uji");

    let first = start_ideas(&product).await?;
    assert_eq!(refusal(start_ideas(&product).await), AiRequestError::AlreadyRunning);
    start_ideas(&other).await?;
    ai_requests::start(AiPurpose::Brief, Some(product.id), Some(content.id), "brief").await?;
    test().await?;
    assert_eq!(refusal(test().await), AiRequestError::AlreadyRunning);
    queue.assert_pushed_times::<RunAiRequest>(4);

    ai_requests::fail(first.id, AiFailure::Timeout).await?;
    start_ideas(&product).await?;

    Ok(())
}

#[laravel::test]
async fn two_starts_at_once_create_one_request(_app: Application) -> laravel::Result<()> {
    committing_app()
        .await?
        .scope(async || {
            let _queue = queue::fake();
            let product = Product::factory().create().await?;
            let mut first = db::begin().await?;
            let started = first.scope(async |_| start_ideas(&product).await).await;

            let (second, waited) = task::join!(start_ideas(&product), async {
                let waited = blocks_another_connection(&mut first).await;

                first.commit().await.and(waited)
            });

            let count = AiRequest::query()
                .filter(AiRequest::product_id.eq(product.id))
                .count()
                .await;

            // Nothing rolls these rows back, and deleting the product deletes its requests...
            product.delete().await?;

            started?;
            assert!(waited?, "the second start never waited for the first");
            assert_eq!(refusal(second), AiRequestError::AlreadyRunning);
            assert_eq!(count?, 1);

            Ok(())
        })
        .await
}

#[laravel::test]
async fn a_start_and_an_answer_for_one_product_do_not_deadlock(_app: Application) -> laravel::Result<()> {
    committing_app()
        .await?
        .scope(async || {
            let _queue = queue::fake();
            let product = Product::factory().create().await?;
            let request = start_ideas(&product).await?;
            let mut answering = db::begin().await?;
            let locked = answering.scope(async |_| Product::lock(product.id).await).await;

            let (started, answered) = task::join!(start_ideas(&product), async {
                let waited = blocks_another_connection(&mut answering).await;
                let stored = answering
                    .scope(async |_| ai_requests::succeed(&request, ideas(5, 20), 1, 1).await)
                    .await;

                answering.commit().await.and(stored).and(waited)
            });

            // Nothing rolls these rows back, and deleting the product deletes its requests...
            product.contents().delete().await?;
            product.delete().await?;

            locked?;
            assert!(answered?, "the start never waited for the answer");
            started?;

            Ok(())
        })
        .await
}

#[laravel::test]
async fn a_pasted_answer_passes_the_same_validation(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(GEMINI, 429);
    let request = run_ideas().await?;

    for (text, expected) in [
        ("Maaf, saya tidak bisa.".to_owned(), AiRequestError::NotJson),
        ("} terbalik {".to_owned(), AiRequestError::NotJson),
        ("{\"ideas\": [".to_owned(), AiRequestError::NotJson),
        (ideas(4, 20).to_string(), AiRequestError::WrongShape),
        (ideas(5, 26).to_string(), AiRequestError::WrongShape),
        ("{}".to_owned(), AiRequestError::WrongShape),
    ] {
        assert_eq!(refusal(ai_requests::paste(&request, &text).await), expected, "{text}");
    }
    assert_eq!(
        AiRequest::find_or_fail(request.id).await?.status,
        AiRequestStatus::Failed
    );

    let fenced = format!("Tentu, ini idenya:\n```json\n{}\n```\nSemoga membantu.", ideas(5, 25));
    ai_requests::paste(&request, &fenced).await?;

    let pasted = AiRequest::find_or_fail(request.id).await?;
    assert_eq!(pasted.status, AiRequestStatus::Pasted);
    assert_eq!(pasted.response, Some(ideas(5, 25)));
    assert_eq!(pasted.error, None);

    // The same stale page may send its answer twice...
    let again = ai_requests::paste(&request, &ideas(5, 1).to_string()).await;
    assert_eq!(refusal(again), AiRequestError::AlreadyAnswered);
    assert_eq!(AiRequest::find_or_fail(request.id).await?.response, Some(ideas(5, 25)));

    Ok(())
}

#[laravel::test]
async fn a_connection_test_takes_no_pasted_answer(_app: Application) -> laravel::Result<()> {
    let request = create!(AiRequest::factory() {
        purpose: AiPurpose::Test,
        product_id: None,
        status: AiRequestStatus::Failed,
        error: AiFailure::Quota,
    })
    .await?;

    assert_eq!(ai_requests::copy_text(&request), None);
    assert_eq!(
        refusal(ai_requests::paste(&request, "{}").await),
        AiRequestError::NothingToPaste
    );

    Ok(())
}

#[laravel::test]
async fn a_late_job_leaves_a_pasted_answer_unchanged(app: Application) -> laravel::Result<()> {
    let request = {
        let _queue = queue::fake();
        start_ideas(&Product::factory().create().await?).await?
    };
    ai_requests::paste(&request, &ideas(5, 25).to_string()).await?;

    let http = client::fake().with(GEMINI, answer(ideas(5, 1)));
    app.job(RunAiRequest {
        ai_request_id: request.id,
    })
    .await
    .assert_succeeded();

    http.assert_nothing_sent();

    // The answer may also arrive while the job is already waiting for the provider...
    ai_requests::succeed(&request, ideas(5, 1), 1, 1).await?;
    ai_requests::fail(request.id, AiFailure::Interrupted).await?;

    let stored = AiRequest::find_or_fail(request.id).await?;
    assert_eq!(stored.status, AiRequestStatus::Pasted);
    assert_eq!(stored.response, Some(ideas(5, 25)));
    assert_eq!(stored.error, None);

    Ok(())
}

#[laravel::test]
async fn a_job_that_breaks_closes_its_request(_app: Application) -> laravel::Result<()> {
    let request = {
        let _queue = queue::fake();
        start_ideas(&Product::factory().create().await?).await?
    };
    let mut unstorable = answer(ideas(5, 20));
    unstorable["usage"]["total_input_tokens"] = json!(i64::from(i32::MAX) + 1);
    let _http = client::fake().with(GEMINI, unstorable);

    let result = RunAiRequest {
        ai_request_id: request.id,
    }
    .dispatch()
    .await;
    assert!(result.is_err());

    let stored = AiRequest::find_or_fail(request.id).await?;
    assert_eq!(stored.status, AiRequestStatus::Failed);
    assert_eq!(stored.error, Some(AiFailure::Interrupted));

    Ok(())
}

#[laravel::test]
async fn a_retry_is_a_new_request_with_the_same_prompt(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        GEMINI,
        client::sequence()
            .push(client::failed_connection())
            .push(answer(ideas(5, 20)))
            .when_empty(429),
    );
    let failed = run_ideas().await?;

    let retried = ai_requests::retry(&failed).await?;
    let retried = AiRequest::find_or_fail(retried.id).await?;

    assert_ne!(retried.id, failed.id);
    assert_eq!(retried.product_id, failed.product_id);
    assert_eq!(retried.prompt, failed.prompt);
    assert_eq!(retried.status, AiRequestStatus::Succeeded);
    assert_eq!(refusal(ai_requests::retry(&retried).await), AiRequestError::CannotRetry);

    let exhausted = run_ideas().await?;
    assert_eq!(exhausted.error, Some(AiFailure::Quota));
    assert_eq!(
        refusal(ai_requests::retry(&exhausted).await),
        AiRequestError::CannotRetry
    );

    Ok(())
}

fn app_without_a_key() -> Application {
    app::testing::configure().with_env("GEMINI_API_KEY", "").create()
}

#[laravel::test(app = app_without_a_key)]
async fn without_a_key_nothing_is_sent_and_pasting_works(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    let request = run_ideas().await?;

    assert_eq!(request.status, AiRequestStatus::Failed);
    assert_eq!(request.error, Some(AiFailure::MissingKey));
    assert_eq!(request.model, None);
    http.assert_nothing_sent();
    assert_eq!(ai_requests::sent_today().await?, 0);

    let copy_text = ai_requests::copy_text(&request).expect("an idea request can be copied");
    for part in ["tepat 5 ide", "\"visual_score\"", "data produk"] {
        assert!(copy_text.contains(part), "{part} is missing");
    }
    ai_requests::paste(&request, &ideas(5, 20).to_string()).await?;

    Ok(())
}

#[laravel::test]
async fn the_count_covers_requests_sent_today_in_wib(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-26T05:00:00Z".parse::<Timestamp>()?);
    for (created_at, model) in [
        ("2026-12-25T16:59:00Z", Some(BALANCED)), // 23:59 WIB, yesterday
        ("2026-12-25T17:00:00Z", Some(BALANCED)), // 00:00 WIB, today
        ("2026-12-26T04:00:00Z", Some(CHEAPEST)),
        ("2026-12-26T04:00:00Z", None), // never sent
    ] {
        create!(AiRequest::factory() { created_at: created_at.parse::<Timestamp>()?, model }).await?;
    }

    assert_eq!(ai_requests::sent_today().await?, 2);

    Ok(())
}

/// The fixture without claims, so it is valid for every product.
fn valid_brief() -> Value {
    let mut brief: Value =
        serde_json::from_str(include_str!("fixtures/brief_manual.json")).expect("the fixture is valid JSON");
    brief["claims_used"] = json!([]);

    brief
}

fn brief_without_a_tip() -> Value {
    let mut brief = valid_brief();
    brief["scenes"][1]["tip"] = json!("");

    brief
}

async fn picked() -> laravel::Result<Content> {
    create!(Content::factory() { status: ContentStatus::Selected, mode: Mode::Manual }).await
}

/// Run one brief request against the faked provider and return the stored row.
async fn run_brief(content: &Content) -> laravel::Result<AiRequest> {
    let request = ai_requests::start(
        AiPurpose::Brief,
        Some(content.product_id),
        Some(content.id),
        "data brief",
    )
    .await?;

    AiRequest::find_or_fail(request.id).await
}

async fn briefs(content: &Content) -> laravel::Result<Vec<BriefSource>> {
    Ok(content
        .briefs()
        .get()
        .await?
        .iter()
        .map(|brief: &Brief| brief.source)
        .collect())
}

async fn status(content: &Content) -> laravel::Result<ContentStatus> {
    Ok(Content::find_or_fail(content.id).await?.status)
}

#[laravel::test]
async fn a_valid_brief_becomes_active(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(GEMINI, answer(valid_brief()));
    let content = picked().await?;

    let request = run_brief(&content).await?;

    assert_eq!((request.status, request.error), (AiRequestStatus::Succeeded, None));
    assert_eq!(briefs(&content).await?, [BriefSource::Ai]);
    assert_eq!(status(&content).await?, ContentStatus::Briefed);
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn a_brief_that_breaks_a_rule_is_asked_for_again(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        GEMINI,
        client::sequence()
            .push(answer(brief_without_a_tip()))
            .push(answer(valid_brief())),
    );
    let content = picked().await?;

    let request = run_brief(&content).await?;

    assert_eq!(request.status, AiRequestStatus::Succeeded);
    assert_eq!((request.input_tokens, request.output_tokens), (Some(1_800), Some(600)));
    assert_eq!(briefs(&content).await?, [BriefSource::Ai]);
    http.assert_sent_count(2);
    let second = http.sent()[1].data()["input"].to_string();
    for part in [
        "data brief",
        "Tiga tes kaos hitam",
        "scenes.1.tip",
        "Adegan 2: tips wajib diisi.",
    ] {
        assert!(second.contains(part), "{part} is missing");
    }

    Ok(())
}

#[laravel::test]
async fn a_brief_that_stays_invalid_is_kept_as_a_draft(_app: Application) -> laravel::Result<()> {
    // The second call may answer badly, not at all, or in the wrong shape...
    for second in [
        client::sequence()
            .push(answer(brief_without_a_tip()))
            .push(answer(brief_without_a_tip())),
        client::sequence().push(answer(brief_without_a_tip())).push(429),
        client::sequence()
            .push(answer(brief_without_a_tip()))
            .push(answer("Maaf, tidak bisa.")),
    ] {
        let http = client::fake().with(GEMINI, second);
        let content = picked().await?;

        let request = run_brief(&content).await?;

        assert_eq!(request.status, AiRequestStatus::Failed);
        assert_eq!(request.error, Some(AiFailure::InvalidOutput));
        assert_eq!(request.response, Some(brief_without_a_tip()));
        assert!(ai_requests::brief_draft(&content).await?.is_some());
        assert!(briefs(&content).await?.is_empty());
        assert_eq!(status(&content).await?, ContentStatus::Selected);
        http.assert_sent_count(2);
    }

    Ok(())
}

#[laravel::test]
async fn a_failed_brief_can_be_retried_or_pasted(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        GEMINI,
        client::sequence().push(500).push(500).push(answer(valid_brief())),
    );
    let (retried, pasted) = (picked().await?, picked().await?);
    let failed = run_brief(&retried).await?;
    let request = run_brief(&pasted).await?;

    ai_requests::retry(&failed).await?;
    assert_eq!(briefs(&retried).await?, [BriefSource::Ai]);

    let copied = ai_requests::copy_text(&request).expect("a brief request can be copied");
    for part in [
        "sutradara video pendek",
        "\"on_screen_text\"",
        "facts.size_chart",
        "data brief",
    ] {
        assert!(copied.contains(part), "{part} is missing");
    }

    assert_eq!(
        refusal(ai_requests::paste(&request, "{}").await),
        AiRequestError::WrongShape
    );
    let refused = ai_requests::paste(&request, &brief_without_a_tip().to_string())
        .await
        .expect_err("the invalid brief was accepted");
    let Some(BriefError::Invalid(problems)) = refused.downcast_ref() else {
        panic!("unexpected error: {refused}");
    };
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].field, "scenes.1.tip");
    assert_eq!(
        AiRequest::find_or_fail(request.id).await?.status,
        AiRequestStatus::Failed
    );
    assert!(briefs(&pasted).await?.is_empty());

    ai_requests::paste(&request, &format!("Ini briefnya:\n{}", valid_brief())).await?;
    assert_eq!(briefs(&pasted).await?, [BriefSource::Pasted]);
    assert_eq!(status(&pasted).await?, ContentStatus::Briefed);

    Ok(())
}

#[laravel::test]
async fn a_brief_for_a_closed_content_is_refused_or_ignored(_app: Application) -> laravel::Result<()> {
    let content = picked().await?;
    let request = {
        let _queue = queue::fake();
        run_brief(&content).await?
    };
    update!(Content::query().filter(Content::id.eq(content.id)) { status: ContentStatus::Review }).await?;

    // The answer that was already on its way is kept, but changes nothing...
    ai_requests::succeed(&request, valid_brief(), 1, 1).await?;
    assert_eq!(
        AiRequest::find_or_fail(request.id).await?.status,
        AiRequestStatus::Succeeded
    );
    assert!(briefs(&content).await?.is_empty());

    let refused = run_brief(&content).await.expect_err("the request was accepted");
    assert_eq!(refused.downcast_ref(), Some(&BriefError::NotOpen));

    Ok(())
}
