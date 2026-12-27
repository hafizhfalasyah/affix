use app::domain::slots::next_free;
use laravel::time::Timestamp;

fn time(text: &str) -> Timestamp {
    text.parse().expect("the test time is valid")
}

fn suggested(now: &str, taken: &[&str]) -> Timestamp {
    let taken: Vec<_> = taken.iter().map(|slot| time(slot)).collect();

    next_free(time(now), &taken).expect("a slot is found")
}

/// 24 December 2026 is a Thursday, and 19:00 WIB is 12:00 UTC.
#[test]
fn the_next_slot_is_a_tuesday_thursday_or_saturday_evening() {
    for (now, slot) in [
        ("2026-12-24T03:00:00Z", "2026-12-24T12:00:00Z"),
        ("2026-12-24T11:59:59Z", "2026-12-24T12:00:00Z"),
        ("2026-12-24T12:00:00Z", "2026-12-26T12:00:00Z"),
        ("2026-12-26T13:00:00Z", "2026-12-29T12:00:00Z"),
    ] {
        assert_eq!(suggested(now, &[]), time(slot), "at {now}");
    }
}

#[test]
fn the_day_follows_wib() {
    // Still Monday in UTC, already Tuesday 00:30 in WIB...
    assert_eq!(suggested("2026-12-28T17:30:00Z", &[]), time("2026-12-29T12:00:00Z"));
    // Still Thursday in UTC, already Friday 00:30 in WIB...
    assert_eq!(suggested("2026-12-24T17:30:00Z", &[]), time("2026-12-26T12:00:00Z"));
}

#[test]
fn a_taken_slot_is_skipped() {
    assert_eq!(
        suggested(
            "2026-12-24T03:00:00Z",
            &["2026-12-24T12:00:00Z", "2026-12-26T12:00:00Z"]
        ),
        time("2026-12-29T12:00:00Z")
    );
    // Another hour on the same day leaves the slot free...
    assert_eq!(
        suggested("2026-12-24T03:00:00Z", &["2026-12-24T05:00:00Z"]),
        time("2026-12-24T12:00:00Z")
    );
}
