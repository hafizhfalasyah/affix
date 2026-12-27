use app::domain::ai_requests;
use app::domain::brief::{self, BriefError, BriefPayload};
use app::domain::content_status::{Action, TransitionError, transition};
use app::http::handlers::contents;
use app::models::{
    AiFailure, AiPurpose, AiRequest, AiRequestStatus, AppSettings, Brief, BriefSource, Content, ContentStatus,
    MaterialSource, Mode, Product, User,
};
use app::testing::{blocks_another_connection, committing_app};
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::{queue, task};
use serde_json::Value;

/// The fixture without claims, so it is valid for every product.
fn valid_payload() -> BriefPayload {
    let mut payload: BriefPayload =
        serde_json::from_str(include_str!("fixtures/brief_manual.json")).expect("the fixture is a brief");
    payload.claims_used.clear();

    payload
}

async fn content(status: ContentStatus) -> laravel::Result<Content> {
    create!(Content::factory() { status, mode: Mode::Manual }).await
}

async fn versions(content: &Content) -> laravel::Result<Vec<(i16, BriefSource, bool)>> {
    Ok(content
        .briefs()
        .order_by(Brief::version.asc())
        .get()
        .await?
        .into_iter()
        .map(|brief| (brief.version, brief.source, brief.is_active))
        .collect())
}

fn refusal(result: laravel::Result<Brief>) -> BriefError {
    result
        .expect_err("the brief was accepted")
        .downcast_ref::<BriefError>()
        .expect("a brief refusal")
        .clone()
}

#[laravel::test]
async fn the_first_brief_makes_the_content_ready(_app: Application) -> laravel::Result<()> {
    let content = content(ContentStatus::Selected).await?;

    brief::store(content.id, BriefSource::Ai, &valid_payload()).await?;

    assert_eq!(versions(&content).await?, [(1, BriefSource::Ai, true)]);
    assert_eq!(Content::find_or_fail(content.id).await?.status, ContentStatus::Briefed);
    assert_eq!(content.status_logs().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn every_change_is_a_new_version(_app: Application) -> laravel::Result<()> {
    let content = content(ContentStatus::Producing).await?;
    let mut payload = valid_payload();

    brief::edit(content.id, None, &payload).await?;
    payload.scenes[1].narration = "Narasi baru".into();
    let edited = brief::edit(content.id, Some(1), &payload).await?;
    brief::store(content.id, BriefSource::Pasted, &payload).await?;

    assert_eq!(edited.payload["scenes"][1]["narration"], "Narasi baru");
    assert_eq!(
        versions(&content).await?,
        [
            (1, BriefSource::Edited, false),
            (2, BriefSource::Edited, false),
            (3, BriefSource::Pasted, true),
        ]
    );
    // Production goes on with the new version...
    assert_eq!(
        Content::find_or_fail(content.id).await?.status,
        ContentStatus::Producing
    );

    Ok(())
}

#[laravel::test]
async fn a_hook_switch_rewrites_the_first_scene_only(_app: Application) -> laravel::Result<()> {
    let content = content(ContentStatus::Briefed).await?;
    let before = valid_payload();
    brief::store(content.id, BriefSource::Ai, &before).await?;

    let switched = brief::choose_hook(content.id, 1, 2).await?;

    let mut expected = before.clone();
    expected.chosen_hook = 2;
    expected.scenes[0].action.clone_from(&before.hooks[2].visual);
    expected.scenes[0].on_screen_text.clone_from(&before.hooks[2].text);
    expected.scenes[0].narration.clone_from(&before.hooks[2].text);
    assert_eq!(serde_json::from_value::<BriefPayload>(switched.payload)?, expected);
    assert_eq!(
        versions(&content).await?,
        [(1, BriefSource::Ai, false), (2, BriefSource::Edited, true)]
    );

    Ok(())
}

#[laravel::test]
async fn a_hook_that_does_not_fit_is_refused(_app: Application) -> laravel::Result<()> {
    let content = content(ContentStatus::Briefed).await?;
    let mut payload = valid_payload();
    payload.hooks[1].text = ["kata"; 9].join(" ");
    brief::store(content.id, BriefSource::Ai, &payload).await?;

    let BriefError::Invalid(problems) = refusal(brief::choose_hook(content.id, 1, 1).await) else {
        panic!("the hook was refused for another reason");
    };
    let fields: Vec<_> = problems.iter().map(|problem| problem.field.as_str()).collect();

    assert_eq!(fields, ["scenes.0.on_screen_text", "scenes.0.narration"]);
    assert!(matches!(
        refusal(brief::choose_hook(content.id, 1, 3).await),
        BriefError::Invalid(_)
    ));
    assert_eq!(versions(&content).await?, [(1, BriefSource::Ai, true)]);

    Ok(())
}

#[laravel::test]
async fn an_invalid_brief_is_never_stored(_app: Application) -> laravel::Result<()> {
    let content = content(ContentStatus::Selected).await?;
    let mut payload = valid_payload();
    payload.scenes[1].tip.clear();

    for result in [
        brief::store(content.id, BriefSource::Ai, &payload).await,
        brief::edit(content.id, None, &payload).await,
    ] {
        assert!(matches!(refusal(result), BriefError::Invalid(_)));
    }

    assert!(versions(&content).await?.is_empty());
    assert_eq!(Content::find_or_fail(content.id).await?.status, ContentStatus::Selected);

    Ok(())
}

#[laravel::test]
async fn a_stale_page_changes_nothing(_app: Application) -> laravel::Result<()> {
    let content = content(ContentStatus::Briefed).await?;
    let payload = valid_payload();

    assert_eq!(refusal(brief::choose_hook(content.id, 1, 1).await), BriefError::Changed);
    brief::store(content.id, BriefSource::Ai, &payload).await?;
    brief::store(content.id, BriefSource::Ai, &payload).await?;

    for based_on in [None, Some(1), Some(3)] {
        assert_eq!(
            refusal(brief::edit(content.id, based_on, &payload).await),
            BriefError::Changed
        );
    }
    assert_eq!(refusal(brief::choose_hook(content.id, 1, 1).await), BriefError::Changed);
    assert_eq!(
        versions(&content).await?,
        [(1, BriefSource::Ai, false), (2, BriefSource::Ai, true)]
    );

    Ok(())
}

#[laravel::test]
async fn only_open_manual_contents_take_a_brief(_app: Application) -> laravel::Result<()> {
    let payload = valid_payload();

    // Later statuses need a schedule or a link, and are refused like Review...
    for status in [
        ContentStatus::Idea,
        ContentStatus::Selected,
        ContentStatus::Briefed,
        ContentStatus::Producing,
        ContentStatus::Review,
        ContentStatus::Archived,
    ] {
        let content = content(status).await?;
        let result = brief::store(content.id, BriefSource::Ai, &payload).await;
        let is_open = matches!(
            status,
            ContentStatus::Selected | ContentStatus::Briefed | ContentStatus::Producing
        );

        assert_eq!(result.is_ok(), is_open, "{status:?}");
        if !is_open {
            assert_eq!(refusal(result), BriefError::NotOpen);
            assert!(versions(&content).await?.is_empty());
        }
    }

    update!(AppSettings::query() { ai_video_enabled: true, ai_monthly_budget_idr: 100_000 }).await?;
    let content = content(ContentStatus::Briefed).await?;
    transition(content.id, Action::ChangeMode { mode: Mode::Ai }).await?;
    assert_eq!(
        refusal(brief::store(content.id, BriefSource::Ai, &payload).await),
        BriefError::NotOpen
    );

    Ok(())
}

#[laravel::test]
async fn two_answers_at_once_leave_one_active_brief(_app: Application) -> laravel::Result<()> {
    committing_app()
        .await?
        .scope(async || {
            let content = content(ContentStatus::Selected).await?;
            let payload = valid_payload();
            let store = || brief::store(content.id, BriefSource::Ai, &payload);
            let mut first = db::begin().await?;
            let stored = first.scope(async |_| store().await).await;

            let (second, waited) = task::join!(store(), async {
                let waited = blocks_another_connection(&mut first).await;

                first.commit().await.and(waited)
            });

            let versions = versions(&content).await;
            let logs = content.status_logs().count().await;

            // Nothing rolls these rows back, so delete them before anything can fail the test...
            Content::query().filter(Content::id.eq(content.id)).delete().await?;
            Product::query()
                .filter(Product::id.eq(content.product_id))
                .delete()
                .await?;

            stored?;
            assert!(waited?, "the second answer never waited for the first");
            second?;
            assert_eq!(versions?, [(1, BriefSource::Ai, false), (2, BriefSource::Ai, true)]);
            assert_eq!(logs?, 1);

            Ok(())
        })
        .await
}

async fn save(
    app: &Application,
    owner: &User,
    content: &Content,
    version: Option<i16>,
    payload: impl ToString,
) -> TestResponse {
    app.post(format!("/contents/{}/briefs", content.id))
        .acting_as(owner)
        .from("/")
        .json(json!({ "version": version, "payload": payload.to_string() }))
        .await
}

async fn page(app: &Application, owner: &User, url: String) -> TestResponse {
    app.get(url).acting_as(owner).await
}

/// A failed request that kept a brief without a tip.
async fn draft(content: &Content) -> laravel::Result<AiRequest> {
    let mut payload = valid_payload();
    payload.scenes[1].tip.clear();

    create!(AiRequest::factory() {
        purpose: AiPurpose::Brief,
        product_id: content.product_id,
        content_id: content.id,
        status: AiRequestStatus::Failed,
        error: AiFailure::InvalidOutput,
        response: serde_json::to_value(payload)?,
    })
    .await
}

#[laravel::test]
async fn the_owner_asks_for_a_brief(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let owner = User::factory().create().await?;
    let content = content(ContentStatus::Selected).await?;
    let ask = || async {
        app.post(format!("/contents/{}/brief-requests", content.id))
            .acting_as(&owner)
            .from(&format!("/contents/{}", content.id))
            .await
    };

    ask().await.assert_redirect_to(format!("/contents/{}", content.id));
    queue.assert_pushed_times::<app::jobs::RunAiRequest>(1);
    let request = AiRequest::query().first_or_fail().await?;
    assert_eq!(request.purpose, AiPurpose::Brief);
    assert_eq!(request.content_id, Some(content.id));
    assert!(request.prompt.contains(&content.title));

    ask()
        .await
        .assert_invalid_messages(&[("brief_request", "Permintaan yang sama masih berjalan.")]);

    page(&app, &owner, format!("/contents/{}", content.id))
        .await
        .assert_inertia()
        .equals("brief", json!(null))
        .equals("can_change_brief", true)
        .equals("brief_request.status", "pending")
        .equals("draft_problems", json!(null));

    let closed = self::content(ContentStatus::Review).await?;
    app.post(format!("/contents/{}/brief-requests", closed.id))
        .acting_as(&owner)
        .from("/")
        .await
        .assert_invalid(&["brief_request"]);

    Ok(())
}

#[laravel::test]
async fn the_content_page_shows_the_brief_and_its_versions(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let content = content(ContentStatus::Selected).await?;
    update!(Product::query().filter(Product::id.eq(content.product_id)) { material_source: MaterialSource::Sample })
        .await?;
    brief::store(content.id, BriefSource::Ai, &valid_payload()).await?;
    let active = brief::choose_hook(content.id, 1, 1).await?;

    let response = page(&app, &owner, format!("/contents/{}", content.id)).await;

    response
        .assert_inertia()
        .equals("brief.id", active.id)
        .equals("brief.version", 2)
        .equals("brief.source_label", "Disunting")
        .equals("brief.payload.chosen_hook", 1)
        .equals("versions.0.is_active", true)
        .equals("versions.1.version", 1)
        .equals("versions.1.source_label", "Dibuat AI")
        .has_count("versions", 2)
        .equals("material_warning", json!(null))
        .equals("brief_request", json!(null))
        .satisfies("brief.copy_text.narration", |text: String| {
            text.lines().count() == 5 && text.starts_with("3 tes sebelum beli kaos hitam\n")
        })
        .satisfies("brief.copy_text.caption", |text: String| {
            text.ends_with("\n#kaospria #outfitpria #kaoshitam #racuntiktokshop")
        })
        .satisfies("brief.copy_text.full", |text: String| {
            [
                "RINGKASAN\n",
                "HOOK\n",
                "2. 3 tes sebelum beli kaos hitam (dipakai)",
                "PERSIAPAN\n",
                "ADEGAN\nAdegan 1, detik 0–3\n",
                "LANGKAH EDIT\n1. ",
                "UPLOAD\n",
                "KLAIM DAN PERINGATAN\n- Peringatan: ",
            ]
            .iter()
            .all(|part| text.contains(part))
                && !text.contains("Produksi belum bisa dimulai")
        });

    Ok(())
}

#[laravel::test]
async fn a_brief_without_material_warns_and_cannot_start_production(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let content = content(ContentStatus::Selected).await?;
    let brief = brief::store(content.id, BriefSource::Ai, &valid_payload()).await?;
    let warns = |text: String| text.contains("Produksi belum bisa dimulai") && text.contains("Minta sampel gratis");

    for url in [format!("/contents/{}", content.id), format!("/briefs/{}", brief.id)] {
        page(&app, &owner, url)
            .await
            .assert_inertia()
            .satisfies("material_warning", warns)
            .satisfies("brief.copy_text.full", warns);
    }

    let refused = transition(
        content.id,
        Action::StartProduction {
            estimated_cost_idr: None,
        },
    )
    .await
    .expect_err("production started without material");
    assert_eq!(refused.downcast_ref(), Some(&TransitionError::MaterialMissing));

    Ok(())
}

#[laravel::test]
async fn an_edit_is_saved_or_refused_beside_its_field(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let content = content(ContentStatus::Selected).await?;
    let active = brief::store(content.id, BriefSource::Ai, &valid_payload()).await?;

    page(&app, &owner, format!("/briefs/{}/edit", active.id))
        .await
        .assert_inertia()
        .component("Briefs/Edit")
        .equals("version", 1)
        .equals("problems", json!([]))
        .equals(
            "sources.0",
            json!({ "value": "facts.colors", "label": "Warna", "is_filled": false }),
        )
        .equals(
            "sources.5",
            json!({ "value": "price_idr", "label": "Harga", "is_filled": true }),
        );

    let mut payload = serde_json::to_value(valid_payload())?;
    payload["scenes"][2]["narration"] = json!("");
    payload["claims_used"] = json!([{ "claim": "Bahan katun", "source": "facts.materials" }]);
    save(&app, &owner, &content, Some(1), &payload)
        .await
        .assert_invalid_messages(&[
            ("scenes.2.narration", "Adegan 3: narasi wajib diisi."),
            (
                "claims_used.0.source",
                "Klaim 1: Bahan kain belum diisi di data produk.",
            ),
        ]);
    for broken in [Value::Null, json!({}), json!("bukan brief")] {
        save(&app, &owner, &content, Some(1), broken)
            .await
            .assert_invalid(&["payload"]);
    }
    save(&app, &owner, &content, Some(1), "a".repeat(50_001))
        .await
        .assert_invalid(&["payload"]);
    save(&app, &owner, &content, None, json!(valid_payload()))
        .await
        .assert_invalid_messages(&[("payload", "Brief sudah berubah sejak halaman ini dibuka.")]);
    assert_eq!(versions(&content).await?.len(), 1);

    let mut payload = valid_payload();
    payload.scenes[2].narration = "Narasi suntingan".into();
    save(&app, &owner, &content, Some(1), json!(payload))
        .await
        .assert_redirect_to_route(contents::show, &content);
    assert_eq!(
        versions(&content).await?,
        [(1, BriefSource::Ai, false), (2, BriefSource::Edited, true)]
    );

    // An old version can still be read, and be the start of a new one...
    page(&app, &owner, format!("/briefs/{}", active.id))
        .await
        .assert_inertia()
        .component("Briefs/Show")
        .equals("brief.is_active", false);
    page(&app, &owner, format!("/briefs/{}/edit", active.id))
        .await
        .assert_inertia()
        .equals("version", 2);

    Ok(())
}

#[laravel::test]
async fn a_draft_can_be_repaired(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let content = content(ContentStatus::Selected).await?;
    let form = format!("/contents/{}/briefs/create", content.id);
    let problems = json!([{ "field": "scenes.1.tip", "message": "Adegan 2: tips wajib diisi." }]);

    page(&app, &owner, form.clone()).await.assert_not_found();
    let request = draft(&content).await?;

    page(&app, &owner, format!("/contents/{}", content.id))
        .await
        .assert_inertia()
        .equals("brief", json!(null))
        .equals("brief_request.id", request.id)
        .equals("draft_problems", &problems);
    page(&app, &owner, form.clone())
        .await
        .assert_inertia()
        .component("Briefs/Edit")
        .equals("version", json!(null))
        .equals("problems", &problems);

    save(&app, &owner, &content, None, json!(valid_payload()))
        .await
        .assert_redirect_to_route(contents::show, &content);

    // A form in another tab is refused, but stays open with what was typed. The content page no
    // longer offers the old draft...
    save(&app, &owner, &content, None, json!(valid_payload()))
        .await
        .assert_invalid(&["payload"]);
    page(&app, &owner, form.clone()).await.assert_ok();
    page(&app, &owner, format!("/contents/{}", content.id))
        .await
        .assert_inertia()
        .equals("content.status", "briefed")
        .equals("brief_request", json!(null))
        .equals("draft_problems", json!(null));

    // A newer answer that fails is offered again. A pasted answer names every problem beside its field...
    let request = draft(&content).await?;
    page(&app, &owner, form).await.assert_ok();
    let mut invalid = valid_payload();
    invalid.scenes[0].tip.clear();
    invalid.hooks.pop();
    app.post(format!("/ai-requests/{}/paste", request.id))
        .acting_as(&owner)
        .from("/")
        .form([("answer", json!(invalid).to_string())])
        .await
        .assert_invalid_messages(&[("answer", "Hook harus 3, sekarang 2.\nAdegan 1: tips wajib diisi.")]);
    assert!(ai_requests::brief_draft(&content).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn a_hook_is_switched_from_the_page(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let content = content(ContentStatus::Briefed).await?;
    brief::store(content.id, BriefSource::Ai, &valid_payload()).await?;
    let switch = |version: &'static str, hook: &'static str| {
        app.put(format!("/contents/{}/hook", content.id))
            .acting_as(&owner)
            .from(&format!("/contents/{}", content.id))
            .form([("version", version), ("hook", hook)])
    };

    switch("1", "2")
        .await
        .assert_redirect_to(format!("/contents/{}", content.id));
    switch("1", "1")
        .await
        .assert_invalid_messages(&[("hook", "Brief sudah berubah sejak halaman ini dibuka.")]);
    switch("2", "7").await.assert_invalid(&["hook"]);
    switch("2", "-1").await.assert_invalid(&["hook"]);
    assert_eq!(versions(&content).await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_closed_content_shows_its_brief_read_only(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let content = content(ContentStatus::Briefed).await?;
    let brief = brief::store(content.id, BriefSource::Ai, &valid_payload()).await?;
    draft(&content).await?;
    update!(Content::query().filter(Content::id.eq(content.id)) { status: ContentStatus::Review }).await?;

    page(&app, &owner, format!("/contents/{}", content.id))
        .await
        .assert_inertia()
        .equals("brief.version", 1)
        .equals("can_change_brief", false)
        .equals("brief_request", json!(null));
    page(&app, &owner, format!("/briefs/{}", brief.id)).await.assert_ok();
    for url in [
        format!("/briefs/{}/edit", brief.id),
        format!("/contents/{}/briefs/create", content.id),
    ] {
        page(&app, &owner, url).await.assert_status(409);
    }
    save(&app, &owner, &content, Some(1), json!(valid_payload()))
        .await
        .assert_invalid(&["payload"]);
    assert_eq!(versions(&content).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_failure_after_a_hook_switch_stays_visible(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let content = content(ContentStatus::Briefed).await?;
    brief::store(content.id, BriefSource::Ai, &valid_payload()).await?;
    let request = create!(AiRequest::factory() {
        purpose: AiPurpose::Brief,
        product_id: content.product_id,
        content_id: content.id,
    })
    .await?;
    brief::choose_hook(content.id, 1, 1).await?;
    ai_requests::fail(request.id, AiFailure::Timeout).await?;

    page(&app, &owner, format!("/contents/{}", content.id))
        .await
        .assert_inertia()
        .equals("brief.version", 2)
        .equals("brief_request.id", request.id)
        .equals("brief_request.status", "failed");

    Ok(())
}

#[laravel::test]
async fn a_draft_survives_a_later_failure_without_an_answer(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let content = content(ContentStatus::Selected).await?;
    draft(&content).await?;
    let failed = create!(AiRequest::factory() {
        purpose: AiPurpose::Brief,
        product_id: content.product_id,
        content_id: content.id,
        status: AiRequestStatus::Failed,
        error: AiFailure::Quota,
    })
    .await?;

    page(&app, &owner, format!("/contents/{}", content.id))
        .await
        .assert_inertia()
        .equals("brief_request.id", failed.id)
        .has_count("draft_problems", 1);
    page(&app, &owner, format!("/contents/{}/briefs/create", content.id))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_retry_uses_the_product_as_it_is_now(_app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let content = content(ContentStatus::Selected).await?;
    let failed = create!(AiRequest::factory() {
        purpose: AiPurpose::Brief,
        product_id: content.product_id,
        content_id: content.id,
        prompt: "harga lama",
        status: AiRequestStatus::Failed,
        error: AiFailure::Overloaded,
    })
    .await?;
    update!(Product::query().filter(Product::id.eq(content.product_id)) { price_idr: 76_543 }).await?;

    let retried = ai_requests::retry(&failed).await?;

    assert!(retried.prompt.contains("76543"));
    assert!(!retried.prompt.contains("harga lama"));

    Ok(())
}
