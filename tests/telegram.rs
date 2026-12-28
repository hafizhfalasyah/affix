use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::domain::brief::{self, Section};
use app::jobs::SendBrief;
use app::models::{AppSettings, Brief, Content, ContentStatus, Mode, User};
use app::services::telegram::{self, TelegramError};
use laravel::http::client::{self, HttpFake, Request};
use laravel::model::{create, update};
use laravel::queue;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

const SEND: &str = "https://api.telegram.org/bot123:RAHASIA/sendMessage";
const UPDATES: &str = "https://api.telegram.org/bot123:RAHASIA/getUpdates";
const CHAT: &str = "7001";

fn with_token() -> Application {
    app::testing::configure()
        .with_env("TELEGRAM_BOT_TOKEN", "123:RAHASIA")
        .create()
}

/// The queue of the real app, so a worker decides what runs again.
fn with_worker() -> Application {
    app::testing::configure()
        .with_env("TELEGRAM_BOT_TOKEN", "123:RAHASIA")
        .with_env("QUEUE_CONNECTION", "database")
        .create()
}

async fn choose_chat(chat_id: Option<&str>) -> laravel::Result<()> {
    update!(AppSettings::query() { telegram_chat_id: chat_id.map(str::to_owned) }).await?;

    Ok(())
}

async fn send(app: &Application, owner: &User, brief: &Brief) -> TestResponse {
    app.post(format!("/briefs/{}/telegram-deliveries", brief.id))
        .acting_as(owner)
        .from(&format!("/contents/{}", brief.content_id))
        .await
}

/// Start without running the job, as when the worker is still busy.
async fn start(app: &Application, owner: &User, brief: &Brief) -> laravel::Result<()> {
    let queue = queue::fake();

    send(app, owner, brief)
        .await
        .assert_redirect_to(format!("/contents/{}", brief.content_id))
        .assert_valid(&[]);
    queue.assert_pushed_times::<SendBrief>(1);

    Ok(())
}

/// The `delivery` prop of the content page.
async fn delivery(app: &Application, owner: &User, brief: &Brief) -> Value {
    let page = app
        .get(format!("/contents/{}", brief.content_id))
        .acting_as(owner)
        .await
        .assert_ok()
        .assert_inertia();

    page.prop("delivery").cloned().unwrap_or_default()
}

fn texts(http: &HttpFake) -> Vec<String> {
    http.sent()
        .iter()
        .map(|request| request.data()["text"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn headings(http: &HttpFake) -> Vec<String> {
    texts(http)
        .iter()
        .map(|text| text.lines().next().unwrap_or_default().to_owned())
        .collect()
}

const HEADINGS: [&str; 7] = [
    "RINGKASAN",
    "HOOK",
    "PERSIAPAN",
    "ADEGAN",
    "LANGKAH EDIT",
    "UPLOAD",
    "KLAIM DAN PERINGATAN",
];

fn section(body: impl Into<String>) -> [Section; 1] {
    [Section {
        title: "Adegan",
        body: body.into(),
    }]
}

fn busy(seconds: u64) -> client::FakeResponse {
    client::response()
        .status(429)
        .json(json!({ "ok": false, "error_code": 429, "parameters": { "retry_after": seconds } }))
}

#[laravel::test]
async fn a_long_section_continues_at_a_scene(_app: Application) {
    let scene = |no| format!("Adegan {no}\n{}", "kata ".repeat(300).trim_end());
    let body = (1..=5).map(scene).collect::<Vec<_>>().join("\n\n");

    let messages = telegram::messages(&section(body));

    // Two scenes of about 1,500 characters fit in one message...
    assert_eq!(
        messages,
        [
            format!("ADEGAN\n{}\n\n{}", scene(1), scene(2)),
            format!("ADEGAN (lanjutan)\n{}\n\n{}", scene(3), scene(4)),
            format!("ADEGAN (lanjutan)\n{}", scene(5)),
        ]
    );
}

#[laravel::test]
async fn text_without_a_break_still_splits_without_losing_a_letter(_app: Application) {
    // An emoji counts as two of Telegram's characters...
    for body in ["a".repeat(9_000), "👕".repeat(5_000)] {
        let messages = telegram::messages(&section(body.as_str()));

        assert!(messages.len() > 1);
        assert!(messages.iter().all(|message| message.encode_utf16().count() < 4_096));
        assert_eq!(
            messages
                .iter()
                .filter_map(|message| message.split_once('\n'))
                .map(|(_, part)| part)
                .collect::<String>(),
            body
        );
    }
}

#[laravel::test]
async fn a_section_that_just_fits_stays_whole(_app: Application) {
    // The title and its line break take seven characters...
    assert_eq!(telegram::messages(&section("a".repeat(4_088))).len(), 1);
    assert_eq!(telegram::messages(&section("a".repeat(4_089))).len(), 2);
}

#[laravel::test(app = with_token)]
async fn a_brief_arrives_in_order_and_unchanged(app: Application) -> laravel::Result<()> {
    let http = client::fake().with(SEND, json!({ "ok": true }));
    let owner = User::factory().create().await?;
    let special = "_tebal_ *miring* [tautan](x) <b>&amp;</b> `kode` 👕 #1!";
    let mut brief = Brief::factory().create().await?;
    let mut payload = brief.payload.clone();
    payload["summary"]["goal"] = json!(special);
    update!(brief { payload }).await?;
    choose_chat(Some(CHAT)).await?;

    send(&app, &owner, &brief)
        .await
        .assert_redirect_to(format!("/contents/{}", brief.content_id));

    assert_eq!(headings(&http), HEADINGS);
    assert!(texts(&http)[0].starts_with(&format!("RINGKASAN\nTujuan: {special}\n")));
    assert!(http.sent().iter().all(|request: &Request| {
        let data = request.data();

        data["chat_id"] == CHAT
            && data["link_preview_options"]["is_disabled"] == true
            && data.get("parse_mode").is_none()
    }));

    let delivery = delivery(&app, &owner, &brief).await;
    assert_eq!(delivery["status"], "sent");
    assert_eq!((&delivery["sent"], &delivery["total"]), (&json!(7), &json!(7)));
    assert_eq!(delivery["message"], json!(null));

    // Sending it again starts over...
    send(&app, &owner, &brief).await;
    http.assert_sent_count(14);

    Ok(())
}

#[laravel::test(app = with_token)]
async fn a_stopped_delivery_sends_only_the_rest(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    choose_chat(Some(CHAT)).await?;

    for (failure, reason) in [
        (client::failed_connection(), "Tidak ada jawaban yang jelas"),
        (500.into(), "Tidak ada jawaban yang jelas"),
        (403.into(), "Telegram menolak mengirim ke chat ini"),
        (401.into(), "Telegram menolak token bot"),
    ] {
        let brief = Brief::factory().create().await?;
        let http = client::fake().with(
            SEND,
            client::sequence().push(200).push(200).push(failure).when_empty(200),
        );

        send(&app, &owner, &brief).await;

        // The failure is not tried again by itself...
        assert_eq!(headings(&http), HEADINGS[..3], "{reason}");
        let stopped = delivery(&app, &owner, &brief).await;
        assert_eq!(stopped["status"], "failed");
        assert_eq!(stopped["sent"], 2);
        let message = stopped["message"].as_str().unwrap_or_default();
        assert!(
            message.starts_with(&format!("Berhenti di pesan 3 dari 7. {reason}")),
            "{message}"
        );
        assert_eq!(
            message.contains("mungkin sudah sampai"),
            reason.starts_with("Tidak ada jawaban")
        );

        send(&app, &owner, &brief).await;

        assert_eq!(headings(&http)[3..], HEADINGS[2..], "{reason}");
        assert_eq!(delivery(&app, &owner, &brief).await["status"], "sent");
    }

    Ok(())
}

#[laravel::test(app = with_token)]
async fn a_busy_telegram_is_asked_again_after_its_pause(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let brief = Brief::factory().create().await?;
    choose_chat(Some(CHAT)).await?;
    let http = client::fake().with(SEND, client::sequence().push(200).push(busy(12)).when_empty(200));
    let brief_id = brief.id;
    start(&app, &owner, &brief).await?;

    app.job(SendBrief { brief_id })
        .await
        .assert_released_after(12.seconds());
    assert_eq!(delivery(&app, &owner, &brief).await["status"], "sending");
    app.job(SendBrief { brief_id }).attempt(2).await.assert_succeeded();

    assert_eq!(headings(&http)[..2], HEADINGS[..2]);
    assert_eq!(headings(&http)[2..], HEADINGS[1..]);
    assert_eq!(delivery(&app, &owner, &brief).await["status"], "sent");

    Ok(())
}

#[laravel::test(app = with_token)]
async fn a_replaced_brief_is_not_sent_any_further(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let content = create!(Content::factory() { status: ContentStatus::Briefed, mode: Mode::Manual }).await?;
    let old = create!(Brief::factory() { content: &content }).await?;
    choose_chat(Some(CHAT)).await?;
    let http = client::fake().with(SEND, client::sequence().push(200).push(busy(12)).when_empty(200));
    let brief_id = old.id;
    start(&app, &owner, &old).await?;
    app.job(SendBrief { brief_id }).await.assert_released();

    let new = brief::edit(content.id, Some(1), &serde_json::from_value(old.payload)?).await?;
    app.job(SendBrief { brief_id }).attempt(2).await.assert_succeeded();

    http.assert_sent_count(2);

    // The new version starts at its first message...
    send(&app, &owner, &new).await;
    assert_eq!(headings(&http)[2..], HEADINGS);

    Ok(())
}

#[laravel::test(app = with_token)]
async fn a_pause_that_does_not_end_goes_to_the_owner(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    choose_chat(Some(CHAT)).await?;

    // The last attempt, and a pause longer than five minutes...
    for (attempt, pause) in [(4, 12), (1, 301)] {
        let brief = Brief::factory().create().await?;
        let _http = client::fake().with(SEND, busy(pause));
        start(&app, &owner, &brief).await?;

        app.job(SendBrief { brief_id: brief.id })
            .attempt(attempt)
            .await
            .assert_succeeded();

        let stopped = delivery(&app, &owner, &brief).await;
        assert_eq!(stopped["status"], "failed");
        assert_eq!(
            stopped["message"],
            format!("Berhenti di pesan 1 dari 7. Telegram meminta jeda. Coba lagi setelah {pause} detik.")
        );
    }

    Ok(())
}

#[laravel::test(app = with_worker)]
async fn a_job_that_breaks_is_not_run_again(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let brief = Brief::factory().create().await?;
    choose_chat(Some(CHAT)).await?;
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let _http = client::fake().with(SEND, move |_: &Request| {
        assert!(
            counted.fetch_add(1, Ordering::Relaxed) == 0,
            "the second call breaks the job"
        );
        200
    });

    send(&app, &owner, &brief).await.assert_valid(&[]);
    assert_eq!(delivery(&app, &owner, &brief).await["status"], "sending");
    app.command("queue:work --stop-when-empty").await.assert_successful();

    assert_eq!(calls.load(Ordering::Relaxed), 2);
    let stopped = delivery(&app, &owner, &brief).await;
    assert_eq!((&stopped["status"], &stopped["sent"]), (&json!("failed"), &json!(1)));
    assert!(
        stopped["message"]
            .as_str()
            .is_some_and(|message| message.contains("Pengiriman terputus") && message.contains("mungkin sudah sampai"))
    );

    Ok(())
}

#[laravel::test(app = with_token)]
async fn a_brief_being_sent_is_not_started_twice(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let brief = Brief::factory().create().await?;
    choose_chat(Some(CHAT)).await?;
    start(&app, &owner, &brief).await?;

    send(&app, &owner, &brief)
        .await
        .assert_invalid_messages(&[("telegram", &TelegramError::AlreadySending.to_string())]);

    let waiting = delivery(&app, &owner, &brief).await;
    assert_eq!((&waiting["status"], &waiting["sent"]), (&json!("sending"), &json!(0)));

    Ok(())
}

#[laravel::test(app = with_token)]
async fn another_chat_gets_the_whole_brief(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let brief = Brief::factory().create().await?;
    let http = client::fake().with(SEND, client::sequence().push(200).push(500).when_empty(200));
    choose_chat(Some(CHAT)).await?;
    send(&app, &owner, &brief).await;

    choose_chat(Some("7002")).await?;
    assert_eq!(delivery(&app, &owner, &brief).await, json!(null));
    send(&app, &owner, &brief).await;

    assert_eq!(headings(&http)[2..], HEADINGS);
    assert!(
        http.sent()[2..]
            .iter()
            .all(|request| request.data()["chat_id"] == "7002")
    );

    Ok(())
}

#[laravel::test]
async fn nothing_is_sent_without_a_token(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let owner = User::factory().create().await?;
    let brief = Brief::factory().create().await?;
    let refusal = TelegramError::NoToken.to_string();
    choose_chat(Some(CHAT)).await?;

    send(&app, &owner, &brief)
        .await
        .assert_invalid_messages(&[("telegram", &refusal)]);
    app.post("/telegram-tests")
        .acting_as(&owner)
        .from("/settings")
        .await
        .assert_invalid_messages(&[("telegram_test", &refusal)]);
    app.post("/telegram-chat-searches")
        .acting_as(&owner)
        .from("/settings")
        .await
        .assert_invalid_messages(&[("telegram_search", &refusal)]);
    app.get(format!("/contents/{}", brief.content_id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("telegram", "no_token");

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = with_token)]
async fn nothing_is_sent_without_a_chat_or_from_an_old_version(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let owner = User::factory().create().await?;
    let brief = Brief::factory().create().await?;

    send(&app, &owner, &brief)
        .await
        .assert_invalid_messages(&[("telegram", &TelegramError::NoChat.to_string())]);
    app.post("/telegram-tests")
        .acting_as(&owner)
        .from("/settings")
        .await
        .assert_invalid_messages(&[("telegram_test", &TelegramError::NoChat.to_string())]);

    choose_chat(Some(CHAT)).await?;
    let old = create!(Brief::factory() { is_active: false }).await?;
    send(&app, &owner, &old).await.assert_invalid_messages(&[(
        "telegram",
        "Brief sudah berubah sejak halaman ini dibuka. Muat ulang halaman, lalu coba lagi.",
    )]);

    http.assert_nothing_sent();

    Ok(())
}

fn update_from(id: i64, kind: &str, first_name: &str, last_name: Option<&str>) -> Value {
    json!({ "update_id": 1, "message": {
        "message_id": 1,
        "chat": { "id": id, "type": kind, "first_name": first_name, "last_name": last_name },
    } })
}

#[laravel::test(app = with_token)]
async fn the_search_lists_each_private_chat_once(app: Application) -> laravel::Result<()> {
    let long = "n".repeat(150);
    let _http = client::fake().with(
        UPDATES,
        client::sequence()
            .push(json!({ "ok": true, "result": [
                update_from(7001, "private", "Raka", Some("Putra")),
                update_from(-55, "group", "Keluarga", None),
                update_from(7002, "private", &long, None),
                { "update_id": 2, "my_chat_member": {} },
                update_from(7001, "private", "Raka", Some("Putra")),
            ] }))
            .push(json!({ "ok": true, "result": [] })),
    );
    let owner = User::factory().create().await?;
    let search = async || {
        app.post("/telegram-chat-searches")
            .acting_as(&owner)
            .from("/settings")
            .follow_redirects()
            .await
            .assert_inertia()
    };

    search().await.flash(
        "telegram_chats",
        json!([{ "id": "7001", "name": "Raka Putra" }, { "id": "7002", "name": "n".repeat(100) }]),
    );
    search().await.flash("telegram_chats", json!([]));

    Ok(())
}

#[laravel::test(app = with_token)]
async fn a_refused_search_explains_itself(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    for (answer, reason) in [
        (401, TelegramError::InvalidToken),
        (404, TelegramError::InvalidToken),
        (409, TelegramError::Unexpected),
        (502, TelegramError::Unclear),
        // An empty answer is no list of chats...
        (200, TelegramError::Unexpected),
    ] {
        let _http = client::fake().with(UPDATES, answer);

        app.post("/telegram-chat-searches")
            .acting_as(&owner)
            .from("/settings")
            .await
            .assert_invalid_messages(&[("telegram_search", &reason.to_string())]);
    }

    Ok(())
}

#[laravel::test(app = with_token)]
async fn the_owner_chooses_a_chat_and_tests_it(app: Application) -> laravel::Result<()> {
    let http = client::fake().with(SEND, json!({ "ok": true }));
    let owner = User::factory().create().await?;
    let choose = async |chat_id: &str| {
        app.put("/telegram-chat")
            .acting_as(&owner)
            .from("/settings")
            .form([("chat_id", chat_id)])
            .await
    };

    for invalid in ["-55", "0", "abc", "7001.5", "99999999999999999999"] {
        choose(invalid).await.assert_invalid_messages(&[(
            "chat_id",
            "Chat ini tidak bisa dipakai. Cari chat lagi, lalu pilih dari daftar.",
        )]);
    }
    choose("")
        .await
        .assert_invalid_messages(&[("chat_id", "Chat wajib diisi.")]);
    app.get("/settings")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("telegram", "no_chat");

    choose(CHAT).await.assert_redirect_to("/settings").assert_valid(&[]);
    app.get("/settings")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("telegram", "ready");

    app.post("/telegram-tests")
        .acting_as(&owner)
        .from("/settings")
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Settings/Index")
        .flash("notice", "Pesan uji terkirim. Buka Telegram untuk melihatnya.");
    http.assert_sent_count(1);
    http.assert_sent(|request| request.data()["chat_id"] == CHAT);

    Ok(())
}
