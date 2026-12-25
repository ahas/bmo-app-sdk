use bmo_app_events::{Events, KEPT};
use futures_util::StreamExt;
use serde_json::json;

fn publish(events: &Events, times: usize) {
    for _ in 0..times {
        events.publish("thing.changed", json!({}), ());
    }
}

#[test]
fn the_window_drops_the_oldest_and_a_number_before_it_is_gone() {
    let events = Events::new();
    let first = events.first();
    publish(&events, KEPT + 1);

    let (kept, gone) = events.after(first);
    assert!(gone);
    assert_eq!(kept.len(), KEPT);
    assert_eq!(kept[0].event.id, first + 2);
    assert!(!events.after(first + 1).1);
    assert!(events.after(first - 1).1);
    assert!(events.follow(Some(first)).is_none());
}

#[tokio::test]
async fn following_gives_the_backlog_then_the_live_events_until_stopped() {
    let events = Events::new();
    let first = events.first();
    publish(&events, 2);

    let followed = events.follow(Some(first + 1)).expect("the number is kept");
    let followed = followed.take_until(events.stopped());
    let mut followed = std::pin::pin!(followed);
    publish(&events, 1);

    for number in [first + 2, first + 3] {
        let record = followed.next().await.expect("an event");
        assert_eq!(record.event.id, number);
    }
    events.stop();
    assert!(followed.next().await.is_none());
}
