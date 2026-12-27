use app::domain::content_status::{
    Action, ActionKind, TransitionError, available_actions, required_checks, save_checks, ticked_checks, transition,
};
use app::models::{
    AppSettings, Brief, Content, ContentStatus, ContentStatusLog, Cost, CostKind, Diagnosis, Evaluation,
    MaterialSource, MediaFile, MediaKind, MetricSnapshot, Mode, Product, Verdict,
};
use app::testing::{blocks_another_connection, committing_app};
use laravel::db::{self, col, values};
use laravel::model::{create, update};
use laravel::task;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil::Date};
use serde_json::Value;

const NOW: &str = "2026-12-24T03:00:00Z";
/// When every content of these tests was created. It cannot go live earlier.
const CREATED: &str = "2026-12-10T03:00:00Z";
const LINK: &str = "https://www.tiktok.com/@contoh/video/7300000000000000001";

/// The specification's table, written out apart from the code it checks.
const TABLE: [(ContentStatus, ActionKind, ContentStatus); 18] = [
    (ContentStatus::Idea, ActionKind::Select, ContentStatus::Selected),
    (ContentStatus::Idea, ActionKind::Reject, ContentStatus::Rejected),
    (ContentStatus::Rejected, ActionKind::Reopen, ContentStatus::Idea),
    (
        ContentStatus::Selected,
        ActionKind::ConfirmBrief,
        ContentStatus::Briefed,
    ),
    (ContentStatus::Selected, ActionKind::ChangeMode, ContentStatus::Selected),
    (ContentStatus::Selected, ActionKind::Archive, ContentStatus::Archived),
    (
        ContentStatus::Briefed,
        ActionKind::StartProduction,
        ContentStatus::Producing,
    ),
    (ContentStatus::Briefed, ActionKind::ChangeMode, ContentStatus::Selected),
    (ContentStatus::Briefed, ActionKind::Archive, ContentStatus::Archived),
    (
        ContentStatus::Producing,
        ActionKind::ChangeMode,
        ContentStatus::Selected,
    ),
    (
        ContentStatus::Producing,
        ActionKind::SubmitForReview,
        ContentStatus::Review,
    ),
    (ContentStatus::Producing, ActionKind::Archive, ContentStatus::Archived),
    (ContentStatus::Review, ActionKind::Revise, ContentStatus::Producing),
    (ContentStatus::Review, ActionKind::Schedule, ContentStatus::Scheduled),
    (ContentStatus::Review, ActionKind::Archive, ContentStatus::Archived),
    (
        ContentStatus::Scheduled,
        ActionKind::CancelSchedule,
        ContentStatus::Review,
    ),
    (ContentStatus::Scheduled, ActionKind::Publish, ContentStatus::Published),
    (ContentStatus::Published, ActionKind::Evaluate, ContentStatus::Evaluated),
];

fn expected_target(from: ContentStatus, action: ActionKind) -> Option<ContentStatus> {
    TABLE
        .iter()
        .find(|row| (row.0, row.1) == (from, action))
        .map(|row| row.2)
}

fn time(text: &str) -> Timestamp {
    text.parse().expect("the test time is valid")
}

fn date(text: &str) -> Date {
    text.parse().expect("the test date is valid")
}

/// An action whose input is valid for a content from `ready`.
fn valid(action: ActionKind) -> Action {
    match action {
        ActionKind::Select => Action::Select { mode: Mode::Manual },
        ActionKind::Reject => Action::Reject {
            reason: "Terlalu mirip".into(),
        },
        ActionKind::Reopen => Action::Reopen,
        ActionKind::ConfirmBrief => Action::ConfirmBrief,
        ActionKind::StartProduction => Action::StartProduction {
            estimated_cost_idr: None,
        },
        ActionKind::ChangeMode => Action::ChangeMode { mode: Mode::Ai },
        ActionKind::SubmitForReview => Action::SubmitForReview,
        ActionKind::Revise => Action::Revise {
            note: "Hook kurang jelas".into(),
        },
        ActionKind::Schedule => Action::Schedule {
            planned_at: time("2026-12-25T12:00:00Z"),
        },
        ActionKind::CancelSchedule => Action::CancelSchedule {
            reason: "Stok habis".into(),
        },
        ActionKind::Publish => publish(LINK),
        ActionKind::Evaluate => evaluate("Hook pertanyaan lebih kuat"),
        ActionKind::Archive => Action::Archive {
            reason: "Produk ditarik".into(),
        },
    }
}

fn publish(link: &str) -> Action {
    Action::Publish {
        tiktok_url: link.into(),
        published_at: time("2026-12-24T02:00:00Z"),
    }
}

fn evaluate(lesson: &str) -> Action {
    Action::Evaluate {
        diagnosis: Diagnosis::Healthy,
        verdict: Verdict::Repeat,
        lesson: lesson.into(),
    }
}

/// A manual content in `status` with nothing prepared, not even material.
async fn bare(status: ContentStatus) -> laravel::Result<Content> {
    let product = Product::factory().create().await?;
    let mode = (!matches!(status, ContentStatus::Idea | ContentStatus::Rejected)).then_some(Mode::Manual);
    let planned_at = (status == ContentStatus::Scheduled).then(|| time("2026-12-25T12:00:00Z"));
    let is_live = matches!(status, ContentStatus::Published | ContentStatus::Evaluated);
    let video_id = is_live.then(|| product.id.to_string());

    create!(Content::factory() {
        product: &product,
        status,
        mode,
        planned_at,
        published_at: is_live.then(|| time("2026-12-16T03:00:00Z")),
        tiktok_url: video_id.as_ref().map(|id| format!("https://www.tiktok.com/@contoh/video/{id}")),
        tiktok_video_id: video_id,
        created_at: time(CREATED),
    })
    .await
}

/// A manual content in `status` that meets the requirements of every action.
async fn ready(status: ContentStatus) -> laravel::Result<Content> {
    let content = bare(status).await?;

    set_material(&content, MaterialSource::Sample).await?;
    create!(Brief::factory() { content: &content }).await?;
    create!(MediaFile::factory() { content: &content }).await?;
    create!(MetricSnapshot::factory() { content: &content }).await?;

    for check in required_checks(false) {
        tick(&content, check.key).await?;
    }

    Ok(content)
}

async fn ready_for_ai(status: ContentStatus) -> laravel::Result<Content> {
    let content = ready(status).await?;

    update!(Content::query().filter(Content::id.eq(content.id)) { mode: Mode::Ai }).await?;
    update!(Brief::query().filter(Brief::content_id.eq(content.id)) { mode: Mode::Ai }).await?;

    Content::find_or_fail(content.id).await
}

async fn set_material(content: &Content, source: MaterialSource) -> laravel::Result<()> {
    update!(Product::query().filter(Product::id.eq(content.product_id)) { material_source: source }).await?;

    Ok(())
}

async fn tick(content: &Content, key: &str) -> laravel::Result<()> {
    db::table("content_checks")
        .insert(values! { content_id: content.id, check_key: key })
        .await?;

    Ok(())
}

async fn untick(content: &Content, key: &str) -> laravel::Result<()> {
    db::table("content_checks")
        .filter(col("content_id").eq(content.id))
        .filter(col("check_key").eq(key))
        .delete()
        .await?;

    Ok(())
}

async fn enable_ai(budget: i64) -> laravel::Result<()> {
    update!(AppSettings::query() { ai_video_enabled: true, ai_monthly_budget_idr: budget }).await?;

    Ok(())
}

/// Everything a transition may write, to prove that a refused one wrote nothing.
async fn recorded(content_id: u64) -> laravel::Result<Value> {
    let content = Content::query()
        .filter(Content::id.eq(content_id))
        .with((Content::status_logs, Content::briefs, Content::evaluation))
        .first_or_fail()
        .await?;
    let checks = db::table("content_checks")
        .filter(col("content_id").eq(content_id))
        .count()
        .await?;

    Ok(json!([content, checks]))
}

async fn assert_refused(content: &Content, action: Action, expected: TransitionError) -> laravel::Result<()> {
    let before = recorded(content.id).await?;
    let error = transition(content.id, action)
        .await
        .expect_err("the transition was accepted");
    let status = if matches!(expected, TransitionError::NotAllowed { .. }) {
        409
    } else {
        422
    };

    assert_eq!(error.downcast_ref::<TransitionError>(), Some(&expected), "{error}");
    assert_eq!(error.status().as_u16(), status);
    assert_eq!(recorded(content.id).await?, before);

    Ok(())
}

async fn logs(content: &Content) -> laravel::Result<Vec<ContentStatusLog>> {
    ContentStatusLog::query()
        .filter(ContentStatusLog::content_id.eq(content.id))
        .get()
        .await
}

#[laravel::test]
async fn only_the_listed_transitions_succeed(app: Application) -> laravel::Result<()> {
    app.travel_to(time(NOW));
    enable_ai(100_000).await?;

    for from in ContentStatus::VARIANTS {
        for action in ActionKind::VARIANTS {
            let content = ready(*from).await?;

            let Some(to) = expected_target(*from, *action) else {
                let refusal = TransitionError::NotAllowed {
                    from: *from,
                    action: *action,
                };

                assert_refused(&content, valid(*action), refusal).await?;
                continue;
            };

            let moved = transition(content.id, valid(*action)).await?;
            let logs = logs(&content).await?;

            assert_eq!(moved.status, to, "{action:?} from {from:?}");
            assert_eq!(Content::find_or_fail(content.id).await?.status, to);
            assert_eq!(logs.len(), 1, "{action:?} from {from:?}");
            assert_eq!(logs[0].from_status, Some(*from));
            assert_eq!(logs[0].to_status, to);
            assert_eq!(logs[0].mode, moved.mode);
        }
    }

    Ok(())
}

#[laravel::test]
async fn an_unknown_content_is_not_found(_app: Application) {
    let error = transition(999_999_999, Action::Reopen)
        .await
        .expect_err("the content exists");

    assert_eq!(error.status().as_u16(), 404);
}

#[laravel::test]
async fn reasons_and_notes_are_logged_without_surrounding_spaces(app: Application) -> laravel::Result<()> {
    app.travel_to(time(NOW));

    for (status, action) in [
        (
            ContentStatus::Idea,
            Action::Reject {
                reason: " Catatan ".into(),
            },
        ),
        (
            ContentStatus::Review,
            Action::Revise {
                note: " Catatan ".into(),
            },
        ),
        (
            ContentStatus::Scheduled,
            Action::CancelSchedule {
                reason: " Catatan ".into(),
            },
        ),
        (
            ContentStatus::Selected,
            Action::Archive {
                reason: " Catatan ".into(),
            },
        ),
    ] {
        let content = ready(status).await?;

        transition(content.id, action).await?;

        assert_eq!(logs(&content).await?[0].note.as_deref(), Some("Catatan"), "{status:?}");
    }

    Ok(())
}

#[laravel::test]
async fn blank_reasons_and_notes_are_refused(app: Application) -> laravel::Result<()> {
    app.travel_to(time(NOW));

    for (status, action, expected) in [
        (
            ContentStatus::Idea,
            Action::Reject { reason: " \n".into() },
            TransitionError::ReasonMissing,
        ),
        (
            ContentStatus::Scheduled,
            Action::CancelSchedule { reason: " ".into() },
            TransitionError::ReasonMissing,
        ),
        (
            ContentStatus::Review,
            Action::Archive { reason: String::new() },
            TransitionError::ReasonMissing,
        ),
        (
            ContentStatus::Review,
            Action::Revise { note: " ".into() },
            TransitionError::RevisionNoteMissing,
        ),
    ] {
        assert_refused(&ready(status).await?, action, expected).await?;
    }

    Ok(())
}

#[laravel::test]
async fn selecting_saves_the_mode(_app: Application) -> laravel::Result<()> {
    enable_ai(100_000).await?;

    for mode in Mode::VARIANTS {
        let content = ready(ContentStatus::Idea).await?;

        transition(content.id, Action::Select { mode: *mode }).await?;

        assert_eq!(Content::find_or_fail(content.id).await?.mode, Some(*mode));
        assert_eq!(logs(&content).await?[0].mode, Some(*mode));
    }

    Ok(())
}

#[laravel::test]
async fn an_archived_product_cannot_be_selected(_app: Application) -> laravel::Result<()> {
    let content = ready(ContentStatus::Idea).await?;

    update!(Product::query().filter(Product::id.eq(content.product_id)) { archived_at: laravel::now() }).await?;

    assert_refused(&content, valid(ActionKind::Select), TransitionError::ProductArchived).await
}

#[laravel::test]
async fn ai_mode_is_refused_until_it_is_enabled(_app: Application) -> laravel::Result<()> {
    let idea = ready(ContentStatus::Idea).await?;
    let selected = ready(ContentStatus::Selected).await?;
    let briefed = ready_for_ai(ContentStatus::Briefed).await?;
    let production = Action::StartProduction {
        estimated_cost_idr: Some(1),
    };

    assert_refused(&idea, Action::Select { mode: Mode::Ai }, TransitionError::AiDisabled).await?;
    assert_refused(
        &selected,
        Action::ChangeMode { mode: Mode::Ai },
        TransitionError::AiDisabled,
    )
    .await?;
    assert_refused(&briefed, production, TransitionError::AiDisabled).await
}

#[laravel::test]
async fn changing_mode_returns_to_selected_and_deactivates_the_brief(_app: Application) -> laravel::Result<()> {
    enable_ai(100_000).await?;

    for from in [
        ContentStatus::Selected,
        ContentStatus::Briefed,
        ContentStatus::Producing,
    ] {
        let content = ready(from).await?;
        let other = ready(from).await?;

        let changed = transition(content.id, Action::ChangeMode { mode: Mode::Ai }).await?;

        assert_eq!(changed.mode, Some(Mode::Ai));
        assert_eq!(changed.status, ContentStatus::Selected);
        assert_eq!(logs(&content).await?[0].mode, Some(Mode::Ai));

        for (content, is_active) in [(&content, false), (&other, true)] {
            let brief = Brief::query()
                .filter(Brief::content_id.eq(content.id))
                .first_or_fail()
                .await?;

            assert_eq!(brief.is_active, is_active, "{from:?}");
        }
    }

    Ok(())
}

#[laravel::test]
async fn an_ai_content_returns_to_manual_while_ai_is_disabled(_app: Application) -> laravel::Result<()> {
    let content = ready_for_ai(ContentStatus::Briefed).await?;

    let changed = transition(content.id, Action::ChangeMode { mode: Mode::Manual }).await?;

    assert_eq!(changed.mode, Some(Mode::Manual));

    Ok(())
}

#[laravel::test]
async fn changing_to_the_same_mode_is_refused(_app: Application) -> laravel::Result<()> {
    enable_ai(100_000).await?;

    let manual = ready(ContentStatus::Briefed).await?;
    let ai = ready_for_ai(ContentStatus::Briefed).await?;

    assert_refused(
        &manual,
        Action::ChangeMode { mode: Mode::Manual },
        TransitionError::SameMode,
    )
    .await?;
    assert_refused(&ai, Action::ChangeMode { mode: Mode::Ai }, TransitionError::SameMode).await
}

#[laravel::test]
async fn confirming_needs_an_active_brief_for_the_same_mode(_app: Application) -> laravel::Result<()> {
    let without = bare(ContentStatus::Selected).await?;
    let inactive = bare(ContentStatus::Selected).await?;
    let other_mode = bare(ContentStatus::Selected).await?;

    create!(Brief::factory() { content: &inactive, is_active: false }).await?;
    create!(Brief::factory() { content: &other_mode, mode: Mode::Ai }).await?;

    for content in [without, inactive, other_mode] {
        assert_refused(&content, Action::ConfirmBrief, TransitionError::BriefMissing).await?;
    }

    Ok(())
}

#[laravel::test]
async fn confirming_needs_a_valid_brief(_app: Application) -> laravel::Result<()> {
    let wrong_shape = bare(ContentStatus::Selected).await?;
    let wrong_duration = bare(ContentStatus::Selected).await?;

    create!(Brief::factory() { content: &wrong_shape, payload: json!({ "schema_version": 1 }) }).await?;
    create!(Brief::factory() { content: &wrong_duration }).await?;
    update!(Content::query().filter(Content::id.eq(wrong_duration.id)) { target_duration_sec: 30 }).await?;

    for content in [wrong_shape, wrong_duration] {
        assert_refused(&content, Action::ConfirmBrief, TransitionError::BriefInvalid).await?;
    }

    Ok(())
}

#[laravel::test]
async fn manual_production_needs_material(_app: Application) -> laravel::Result<()> {
    let content = ready(ContentStatus::Briefed).await?;

    set_material(&content, MaterialSource::None).await?;

    let production = valid(ActionKind::StartProduction);

    assert_refused(&content, production, TransitionError::MaterialMissing).await
}

#[laravel::test]
async fn ai_production_needs_an_estimate(_app: Application) -> laravel::Result<()> {
    enable_ai(100_000).await?;

    let content = ready_for_ai(ContentStatus::Briefed).await?;

    for estimated_cost_idr in [None, Some(-1)] {
        let production = Action::StartProduction { estimated_cost_idr };

        assert_refused(&content, production, TransitionError::EstimateMissing).await?;
    }

    Ok(())
}

#[laravel::test]
async fn ai_production_stays_within_this_wib_months_limit(app: Application) -> laravel::Result<()> {
    // 1 January in WIB, while UTC is still in December.
    app.travel_to(time("2026-12-31T18:00:00Z"));
    enable_ai(100_000).await?;

    for (kind, amount_idr, incurred_on) in [
        (CostKind::AiVideo, 50_000, "2027-01-01"),
        (CostKind::AiText, 10_000, "2027-01-31"),
        (CostKind::Tool, 90_000, "2027-01-01"),
        (CostKind::AiVideo, 90_000, "2026-12-31"),
        (CostKind::AiVideo, 90_000, "2027-02-01"),
    ] {
        create!(Cost::factory() { kind, amount_idr, incurred_on: date(incurred_on) }).await?;
    }

    let content = ready_for_ai(ContentStatus::Briefed).await?;
    let production = |cost| Action::StartProduction {
        estimated_cost_idr: Some(cost),
    };

    assert_refused(&content, production(40_001), TransitionError::OverBudget).await?;
    transition(content.id, production(40_000)).await?;

    Ok(())
}

#[laravel::test]
async fn review_needs_a_current_final_video(_app: Application) -> laravel::Result<()> {
    let without = bare(ContentStatus::Producing).await?;
    let replaced = bare(ContentStatus::Producing).await?;
    let clip_only = bare(ContentStatus::Producing).await?;

    create!(MediaFile::factory() { content: &replaced, is_current: false }).await?;
    create!(MediaFile::factory() { content: &clip_only, kind: MediaKind::RawClip }).await?;

    for content in [without, replaced, clip_only] {
        assert_refused(&content, Action::SubmitForReview, TransitionError::FinalVideoMissing).await?;
    }

    Ok(())
}

#[laravel::test]
async fn a_revision_clears_only_its_own_checks(_app: Application) -> laravel::Result<()> {
    let content = ready(ContentStatus::Review).await?;
    let other = ready(ContentStatus::Review).await?;

    transition(content.id, valid(ActionKind::Revise)).await?;

    let remaining: Vec<i64> = db::table("content_checks").distinct().pluck("content_id").await?;

    assert_eq!(remaining, [other.id as i64]);

    Ok(())
}

#[laravel::test]
async fn scheduling_saves_the_time_and_canceling_clears_it(app: Application) -> laravel::Result<()> {
    app.travel_to(time(NOW));

    let planned_at = time("2026-12-24T03:00:01Z");
    let content = ready(ContentStatus::Review).await?;

    transition(content.id, Action::Schedule { planned_at }).await?;
    assert_eq!(Content::find_or_fail(content.id).await?.planned_at, Some(planned_at));

    transition(content.id, valid(ActionKind::CancelSchedule)).await?;
    assert_eq!(Content::find_or_fail(content.id).await?.planned_at, None);

    Ok(())
}

#[laravel::test]
async fn the_schedule_must_be_in_the_future(app: Application) -> laravel::Result<()> {
    app.travel_to(time(NOW));

    let content = ready(ContentStatus::Review).await?;

    for planned_at in [time(NOW), time("2026-12-24T02:59:59Z")] {
        let schedule = Action::Schedule { planned_at };

        assert_refused(&content, schedule, TransitionError::PlannedAtNotFuture).await?;
    }

    Ok(())
}

#[laravel::test]
async fn scheduling_needs_every_required_check(app: Application) -> laravel::Result<()> {
    app.travel_to(time(NOW));

    let content = ready(ContentStatus::Review).await?;
    let keys: Vec<_> = required_checks(true).map(|check| check.key).collect();

    assert_eq!(
        keys,
        [
            "product_match",
            "claims_match",
            "no_face",
            "hook_visible",
            "original",
            "music_allowed",
            "ai_label",
            "cart_ready"
        ]
    );

    for check in required_checks(false) {
        untick(&content, check.key).await?;

        let missing = TransitionError::ChecksMissing(vec![check.text]);

        assert!(missing.to_string().contains(check.text));
        assert_refused(&content, valid(ActionKind::Schedule), missing).await?;
        tick(&content, check.key).await?;
    }

    Ok(())
}

#[laravel::test]
async fn saving_checks_replaces_the_ticks(_app: Application) -> laravel::Result<()> {
    let content = bare(ContentStatus::Review).await?;
    let video = create!(MediaFile::factory() { content: &content }).await?;
    let other = ready(ContentStatus::Review).await?;
    let checked_at = || {
        db::table("content_checks")
            .filter(col("content_id").eq(content.id))
            .filter(col("check_key").eq("no_face"))
            .value::<Timestamp>("checked_at")
    };

    db::table("content_checks")
        .insert(values! { content_id: content.id, check_key: "no_face", checked_at: time(NOW) })
        .await?;
    save_checks(
        content.id,
        video.id,
        &["no_face".into(), "original".into(), "original".into()],
    )
    .await?;
    let mut ticked = ticked_checks(content.id).await?;
    ticked.sort();
    assert_eq!(ticked, ["no_face", "original"]);
    assert_eq!(checked_at().await?, Some(time(NOW)));

    save_checks(content.id, video.id, &["original".into()]).await?;
    assert_eq!(ticked_checks(content.id).await?, ["original"]);
    save_checks(content.id, video.id, &[]).await?;
    assert!(ticked_checks(content.id).await?.is_empty());
    assert_eq!(ticked_checks(other.id).await?.len(), 7);

    Ok(())
}

#[laravel::test]
async fn unknown_checks_and_other_statuses_are_refused(_app: Application) -> laravel::Result<()> {
    let content = bare(ContentStatus::Review).await?;
    let video = create!(MediaFile::factory() { content: &content }).await?;
    let refused = async |id: u64, key: &str, expected: TransitionError| {
        let error = save_checks(id, video.id, &["no_face".into(), key.into()])
            .await
            .expect_err("the checks were accepted");

        assert_eq!(error.downcast_ref::<TransitionError>(), Some(&expected), "{error}");
    };

    // Without AI media, its label is not a check of this content...
    for key in ["", "lainnya", "ai_label"] {
        refused(content.id, key, TransitionError::UnknownCheck).await;
    }

    let scheduled = bare(ContentStatus::Scheduled).await?;
    refused(
        scheduled.id,
        "original",
        TransitionError::NotAllowed {
            from: ContentStatus::Scheduled,
            action: ActionKind::Schedule,
        },
    )
    .await;
    assert!(ticked_checks(content.id).await?.is_empty());
    assert!(ticked_checks(scheduled.id).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn the_ai_label_is_required_only_with_ai_media(app: Application) -> laravel::Result<()> {
    app.travel_to(time(NOW));

    let content = ready(ContentStatus::Review).await?;

    update!(Content::query().filter(Content::id.eq(content.id)) { uses_ai_media: true }).await?;

    let missing = TransitionError::ChecksMissing(vec!["Label AI akan diaktifkan"]);

    assert_refused(&content, valid(ActionKind::Schedule), missing).await?;
    tick(&content, "ai_label").await?;
    transition(content.id, valid(ActionKind::Schedule)).await?;

    Ok(())
}

#[laravel::test]
async fn publishing_saves_the_clean_link_and_time(_app: Application) -> laravel::Result<()> {
    let content = ready(ContentStatus::Scheduled).await?;
    let link = format!(" {LINK}?is_from_webapp=1&sender_device=pc#komentar ");

    transition(content.id, publish(&link)).await?;

    let content = Content::find_or_fail(content.id).await?;

    assert_eq!(content.tiktok_url.as_deref(), Some(LINK));
    assert_eq!(content.tiktok_video_id.as_deref(), Some("7300000000000000001"));
    assert_eq!(content.published_at, Some(time("2026-12-24T02:00:00Z")));

    Ok(())
}

#[laravel::test]
async fn a_video_goes_live_after_its_content_was_created_and_not_in_the_future(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(time(NOW));

    let content = ready(ContentStatus::Scheduled).await?;
    let published_at = |text: &str| Action::Publish {
        tiktok_url: LINK.into(),
        published_at: time(text),
    };

    assert_refused(
        &content,
        published_at("2026-12-24T03:01:00Z"),
        TransitionError::PublishedAtInFuture,
    )
    .await?;
    for too_early in ["0026-12-24T02:00:00Z", "2026-12-10T02:59:00Z"] {
        assert_refused(
            &content,
            published_at(too_early),
            TransitionError::PublishedAtBeforeContent,
        )
        .await?;
    }
    transition(content.id, published_at(NOW)).await?;

    let second = ready(ContentStatus::Scheduled).await?;
    transition(
        second.id,
        Action::Publish {
            tiktok_url: "https://www.tiktok.com/@contoh/video/2".into(),
            published_at: time(CREATED),
        },
    )
    .await?;

    Ok(())
}

#[laravel::test]
async fn links_to_anything_but_a_tiktok_video_are_refused(_app: Application) -> laravel::Result<()> {
    let content = ready(ContentStatus::Scheduled).await?;

    for link in [
        "",
        "http://www.tiktok.com/@contoh/video/73",
        "https://www.tiktok.com.example.com/@contoh/video/73",
        "https://example.com/https://www.tiktok.com/@contoh/video/73",
        "https://vt.tiktok.com/ZSabc123/",
        "https://www.tiktok.com/@contoh",
        "https://www.tiktok.com/@contoh/photo/73",
        "https://www.tiktok.com/@contoh/video/",
        "https://www.tiktok.com/@contoh/video/73abc",
        "https://www.tiktok.com/@contoh/video/73/lain",
        "https://www.tiktok.com/@/video/73",
        "https://www.tiktok.com/@con toh/video/73",
    ] {
        assert_refused(&content, publish(link), TransitionError::InvalidLink).await?;
    }

    Ok(())
}

#[laravel::test]
async fn a_video_belongs_to_one_content(_app: Application) -> laravel::Result<()> {
    let first = ready(ContentStatus::Scheduled).await?;
    let second = ready(ContentStatus::Scheduled).await?;

    transition(first.id, publish(LINK)).await?;

    // The same video under a renamed account is still the same video.
    for link in [LINK, "https://www.tiktok.com/@nama.baru/video/7300000000000000001"] {
        assert_refused(&second, publish(link), TransitionError::LinkUsed).await?;
    }

    Ok(())
}

#[laravel::test]
async fn evaluating_saves_the_verdict_and_lesson(app: Application) -> laravel::Result<()> {
    app.travel_to(time(NOW));

    let content = ready(ContentStatus::Published).await?;

    transition(content.id, evaluate(" Tampilkan harga lebih awal ")).await?;

    let evaluation = Evaluation::query()
        .filter(Evaluation::content_id.eq(content.id))
        .first_or_fail()
        .await?;

    assert_eq!(evaluation.diagnosis, Diagnosis::Healthy);
    assert_eq!(evaluation.verdict, Verdict::Repeat);
    assert_eq!(evaluation.lesson, "Tampilkan harga lebih awal");

    Ok(())
}

#[laravel::test]
async fn evaluating_needs_seven_days_metrics_and_a_lesson(app: Application) -> laravel::Result<()> {
    let content = ready(ContentStatus::Published).await?;
    let without_metrics = bare(ContentStatus::Published).await?;

    // Both went live on 16 December at 03:00 UTC.
    app.travel_to(time("2026-12-23T02:00:00Z"));
    assert_refused(&content, evaluate("Pelajaran"), TransitionError::TooEarly).await?;

    app.travel_to(time("2026-12-23T03:00:00Z"));
    assert_refused(&without_metrics, evaluate("Pelajaran"), TransitionError::MetricsMissing).await?;
    assert_refused(&content, evaluate(" "), TransitionError::LessonMissing).await?;
    transition(content.id, evaluate("Pelajaran")).await?;

    Ok(())
}

#[laravel::test]
async fn available_actions_are_the_listed_ones(app: Application) -> laravel::Result<()> {
    app.travel_to(time(NOW));
    enable_ai(100_000).await?;

    for status in ContentStatus::VARIANTS {
        let available = available_actions(&ready(*status).await?).await?;
        let expected: Vec<_> = ActionKind::VARIANTS
            .iter()
            .copied()
            .filter(|action| expected_target(*status, *action).is_some())
            .collect();
        let actions: Vec<_> = available.iter().map(|available| available.action).collect();

        assert_eq!(actions, expected, "{status:?}");
        assert!(available.iter().all(|available| available.locked_reason.is_none()));
    }

    Ok(())
}

#[laravel::test]
async fn locked_actions_say_what_is_missing(app: Application) -> laravel::Result<()> {
    app.travel_to(time("2026-12-17T03:00:00Z"));

    for (status, action, reason) in [
        (
            ContentStatus::Selected,
            ActionKind::ConfirmBrief,
            "Belum ada brief aktif untuk mode konten ini.",
        ),
        (
            ContentStatus::Selected,
            ActionKind::ChangeMode,
            "Mode AI belum diaktifkan.",
        ),
        (
            ContentStatus::Briefed,
            ActionKind::StartProduction,
            "Bahan produk belum ada. Tentukan sumber bahannya di halaman produk.",
        ),
        (
            ContentStatus::Producing,
            ActionKind::SubmitForReview,
            "Video final belum diunggah.",
        ),
        (
            ContentStatus::Published,
            ActionKind::Evaluate,
            "Video belum tayang selama 7 hari.",
        ),
    ] {
        assert_eq!(
            locked_reason(&bare(status).await?, action).await?.as_deref(),
            Some(reason)
        );
    }

    let idea = bare(ContentStatus::Idea).await?;
    let review = ready(ContentStatus::Review).await?;

    assert_eq!(locked_reason(&idea, ActionKind::Select).await?, None);
    update!(Product::query().filter(Product::id.eq(idea.product_id)) { archived_at: laravel::now() }).await?;
    untick(&review, "no_face").await?;

    assert_eq!(
        locked_reason(&idea, ActionKind::Select).await?.as_deref(),
        Some("Produk konten ini sudah diarsipkan.")
    );
    assert_eq!(
        locked_reason(&review, ActionKind::Schedule).await?.as_deref(),
        Some("Checklist belum lengkap: Tidak ada wajah asli, termasuk di pantulan.")
    );

    Ok(())
}

async fn locked_reason(content: &Content, action: ActionKind) -> laravel::Result<Option<String>> {
    let available = available_actions(content).await?;
    let entry = available.into_iter().find(|available| available.action == action);

    Ok(entry.expect("the action is listed").locked_reason)
}

#[laravel::test]
async fn concurrent_transitions_cannot_both_succeed(_app: Application) -> laravel::Result<()> {
    committing_app()
        .await?
        .scope(async || {
            let content = bare(ContentStatus::Idea).await?;
            let mut first = db::begin().await?;
            let rejected = first
                .scope(async |_| transition(content.id, valid(ActionKind::Reject)).await)
                .await;

            let (selected, waited) = task::join!(transition(content.id, valid(ActionKind::Select)), async {
                let waited = blocks_another_connection(&mut first).await;

                first.commit().await.and(waited)
            });

            let stored = Content::find_or_fail(content.id).await;
            let logs = logs(&content).await;

            // Nothing rolls these rows back, so delete them before anything can fail the test.
            Content::query().filter(Content::id.eq(content.id)).delete().await?;
            Product::query()
                .filter(Product::id.eq(content.product_id))
                .delete()
                .await?;

            rejected?;
            assert!(waited?, "the second transition never waited for the first");
            assert_eq!(
                selected
                    .expect_err("both transitions succeeded")
                    .downcast_ref::<TransitionError>(),
                Some(&TransitionError::NotAllowed {
                    from: ContentStatus::Rejected,
                    action: ActionKind::Select
                })
            );
            assert_eq!(stored?.status, ContentStatus::Rejected);
            assert_eq!(logs?.len(), 1);

            Ok(())
        })
        .await
}
