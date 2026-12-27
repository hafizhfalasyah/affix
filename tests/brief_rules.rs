use app::domain::brief::{BriefPayload, ClaimSource, problems};
use app::models::{Product, ProductFacts};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde_json::Value;

const DURATION: i16 = 25;

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/brief_manual.json")).expect("the fixture is valid JSON")
}

/// The product the fixture was written for.
async fn product() -> laravel::Result<Product> {
    create!(Product::factory() {
        facts: (ProductFacts {
            colors: vec!["Hitam".into()],
            sizes: vec!["L".into()],
            ..ProductFacts::default()
        }),
    })
    .await
}

fn typed(payload: Value) -> BriefPayload {
    serde_json::from_value(payload).expect("the payload has the right shape")
}

/// The fields with a problem after one change to the fixture.
fn fields(product: &Product, path: &str, value: Value) -> Vec<String> {
    let mut payload = fixture();
    *payload
        .pointer_mut(path)
        .unwrap_or_else(|| panic!("{path} does not exist")) = value;

    problems(&typed(payload), product, DURATION)
        .into_iter()
        .map(|problem| problem.field)
        .collect()
}

fn words(count: usize) -> Value {
    json!(vec!["kata"; count].join(" "))
}

fn hashtags(count: usize) -> Value {
    json!(vec!["#kaospria"; count])
}

fn items(count: usize) -> Value {
    json!(vec!["butir"; count])
}

/// A brief of `count` scenes that ends on time.
fn with_scenes(count: i16) -> BriefPayload {
    let mut payload = typed(fixture());
    let scene = payload.scenes[0].clone();

    payload.scenes = (0..count)
        .map(|index| {
            let mut scene = scene.clone();
            scene.no = index + 1;
            scene.start_sec = index * 3;
            scene.end_sec = if index + 1 == count { DURATION } else { index * 3 + 3 };
            scene
        })
        .collect();

    payload
}

#[laravel::test]
async fn the_fixture_is_valid(_app: Application) -> laravel::Result<()> {
    assert_eq!(problems(&typed(fixture()), &product().await?, DURATION), []);
    // The typed payload keeps every key of the contract...
    assert_eq!(serde_json::to_value(typed(fixture()))?, fixture());

    Ok(())
}

#[laravel::test]
async fn each_rule_reports_the_field_that_breaks_it(_app: Application) -> laravel::Result<()> {
    let product = product().await?;

    for (path, value, field) in [
        // 1: the version, and every section filled
        ("/schema_version", json!(2), "schema_version"),
        ("/summary/goal", json!(" "), "summary.goal"),
        ("/hooks/1/visual", json!(""), "hooks.1.visual"),
        ("/preparation/items", items(0), "preparation.items"),
        ("/preparation/items/2", json!(""), "preparation.items.2"),
        ("/preparation/phone_setup", items(0), "preparation.phone_setup"),
        ("/preparation/location", json!(""), "preparation.location"),
        ("/publishing/suggested_slot", json!(""), "publishing.suggested_slot"),
        ("/publishing/cart_product", json!(""), "publishing.cart_product"),
        ("/claims_used/0/claim", json!(""), "claims_used.0.claim"),
        ("/warnings/0", json!(""), "warnings.0"),
        // 2: three hooks, one chosen
        (
            "/hooks",
            json!([{ "text": "a", "visual": "b" }, { "text": "c", "visual": "d" }]),
            "hooks",
        ),
        ("/chosen_hook", json!(3), "chosen_hook"),
        // 3: scenes in order without gaps
        ("/scenes/1/no", json!(3), "scenes.1.no"),
        ("/scenes/0/start_sec", json!(-1), "scenes.0.start_sec"),
        ("/scenes/2/start_sec", json!(9), "scenes.2.start_sec"),
        // 4: one duration everywhere
        ("/summary/duration_sec", json!(24), "summary.duration_sec"),
        ("/scenes/4/end_sec", json!(26), "scenes.4.end_sec"),
        // 6: narration that can be spoken in time
        ("/scenes/1/narration", words(14), "scenes.1.narration"),
        // 7: short texts
        ("/scenes/1/on_screen_text", words(9), "scenes.1.on_screen_text"),
        ("/publishing/caption", json!("a".repeat(151)), "publishing.caption"),
        ("/publishing/hashtags", hashtags(2), "publishing.hashtags"),
        ("/publishing/hashtags", hashtags(6), "publishing.hashtags"),
        ("/publishing/hashtags/1", json!("kaospria"), "publishing.hashtags.1"),
        ("/publishing/hashtags/1", json!("#"), "publishing.hashtags.1"),
        ("/publishing/hashtags/1", json!("#kaos pria"), "publishing.hashtags.1"),
        ("/publishing/hashtags/1", json!(" "), "publishing.hashtags.1"),
        // 8: help for every scene
        ("/scenes/3/tip", json!(""), "scenes.3.tip"),
        ("/scenes/3/backup", json!(" "), "scenes.3.backup"),
        // 9: claims backed by the product
        (
            "/claims_used/0/source",
            json!("facts.materials"),
            "claims_used.0.source",
        ),
        // 10: enough steps
        ("/preparation/face_safety", items(1), "preparation.face_safety"),
        ("/editing_steps", items(5), "editing_steps"),
        ("/publishing/steps", items(4), "publishing.steps"),
        // Limits on length
        ("/scenes/3/tip", json!("a".repeat(501)), "scenes.3.tip"),
        ("/editing_steps", items(21), "editing_steps"),
    ] {
        assert_eq!(fields(&product, path, value), [field], "{path}");
    }

    Ok(())
}

#[laravel::test]
async fn the_first_scene_ends_by_second_three(_app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let mut payload = typed(fixture());
    payload.scenes[0].end_sec = 4;
    payload.scenes[1].start_sec = 4;

    let found = problems(&payload, &product, DURATION);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].field, "scenes.0.end_sec");

    Ok(())
}

#[laravel::test]
async fn a_scene_lasts_at_least_a_second(_app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let mut payload = typed(fixture());
    payload.scenes[1].end_sec = 3;
    payload.scenes[2].start_sec = 3;

    let found = problems(&payload, &product, DURATION);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].field, "scenes.1.end_sec");

    // Extreme times are refused as well, not a crash...
    payload.scenes[1].start_sec = i16::MIN;
    payload.scenes[1].end_sec = i16::MAX;
    assert!(!problems(&payload, &product, DURATION).is_empty());

    Ok(())
}

#[laravel::test]
async fn three_to_eight_scenes_are_allowed(_app: Application) -> laravel::Result<()> {
    let product = product().await?;

    for (count, expected) in [(2, vec!["scenes"]), (3, vec![]), (8, vec![]), (9, vec!["scenes"])] {
        let found = problems(&with_scenes(count), &product, DURATION);
        let fields: Vec<_> = found.iter().map(|problem| problem.field.as_str()).collect();

        // The ninth scene cannot fit in 25 seconds as well, so look at the count only...
        assert_eq!(fields.contains(&"scenes"), !expected.is_empty(), "{count} scenes");
        assert_eq!(fields.is_empty(), expected.is_empty(), "{count} scenes");
    }
    let without_scenes = with_scenes(0);
    assert_eq!(problems(&without_scenes, &product, DURATION)[0].field, "scenes");

    Ok(())
}

#[laravel::test]
async fn exact_limits_are_allowed(_app: Application) -> laravel::Result<()> {
    let product = product().await?;

    for (path, value) in [
        // Five seconds allow 12.5 words, rounded up...
        ("/scenes/1/narration", words(13)),
        ("/scenes/1/on_screen_text", words(8)),
        ("/publishing/caption", json!("é".repeat(150))),
        ("/publishing/hashtags", hashtags(3)),
        ("/publishing/hashtags", hashtags(5)),
        ("/preparation/face_safety", items(2)),
        ("/editing_steps", items(6)),
        ("/editing_steps", items(20)),
        ("/publishing/steps", items(5)),
        ("/scenes/3/tip", json!("é".repeat(500))),
    ] {
        assert_eq!(fields(&product, path, value), [""; 0], "{path}");
    }

    Ok(())
}

#[laravel::test]
async fn claims_or_warnings_fill_the_last_section(_app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let mut payload = typed(fixture());

    payload.warnings.clear();
    assert_eq!(problems(&payload, &product, DURATION), []);

    payload.claims_used.clear();
    assert_eq!(problems(&payload, &product, DURATION)[0].field, "claims_used");

    payload.warnings.push("Jangan menyebut bahan".into());
    assert_eq!(problems(&payload, &product, DURATION), []);

    Ok(())
}

#[laravel::test]
async fn the_content_sets_the_duration(_app: Application) -> laravel::Result<()> {
    let found = problems(&typed(fixture()), &product().await?, 30);
    let fields: Vec<_> = found.iter().map(|problem| problem.field.as_str()).collect();

    assert_eq!(fields, ["summary.duration_sec", "scenes.4.end_sec"]);

    Ok(())
}

#[laravel::test]
async fn a_claim_needs_its_product_value(_app: Application) -> laravel::Result<()> {
    let empty = Product::factory().create().await?;
    let filled = create!(Product::factory() {
        price_idr: 89_000,
        rating: "4.8".parse::<Decimal>()?,
        facts: (ProductFacts {
            colors: vec!["Hitam".into()],
            materials: vec!["Katun".into()],
            sizes: vec!["L".into()],
            features: vec!["Kerah rib".into()],
            size_chart: Some("L: 52 cm".into()),
        }),
    })
    .await?;

    for source in ClaimSource::VARIANTS {
        let mut payload = typed(fixture());
        payload.claims_used.truncate(1);
        payload.claims_used[0].source = *source;

        assert_eq!(problems(&payload, &filled, DURATION), [], "{source:?}");

        let refused = problems(&payload, &empty, DURATION);
        // Every product has a price...
        if *source == ClaimSource::Price {
            assert_eq!(refused, []);
            continue;
        }
        assert_eq!(refused.len(), 1, "{source:?}");
        assert_eq!(refused[0].field, "claims_used.0.source");
        assert!(refused[0].message.contains(source.label()), "{source:?}");
    }

    Ok(())
}

#[laravel::test]
async fn an_unknown_source_has_the_wrong_shape(_app: Application) {
    let mut payload = fixture();
    payload["claims_used"][0]["source"] = json!("facts.brand");

    assert!(serde_json::from_value::<BriefPayload>(payload).is_err());
}
