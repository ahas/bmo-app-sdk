//! The reach over an application's rows: whose a row is by its two owner columns, a list narrowed by its
//! parameters, a write allowed to the row's person and its unit's heads, and everything else refused.

use std::time::Duration;

use axum::Json;
use axum::extract::Path;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use bmo_app_service::{Acting, Chain, Narrowing, Owner, Reach, Scope};
use serde_json::json;

const KEY: &str = "app-a.unit-rows";
const HEAD: i64 = 1;
const MEMBER: i64 = 2;

// A stand-in account service: the person HEAD writes the links of unit 10 and of unit 11 below it, and nobody
// else's; unit 10's subtree is 10 and 11.
async fn stand() -> Chain {
    let app = axum::Router::new()
        .route(
            "/chain/kinds/{key}/links/{link}",
            get(
                |Path((_key, link)): Path<(String, String)>, headers: HeaderMap| async move {
                    let caller = headers["Owner-Key"]
                        .to_str()
                        .unwrap()
                        .parse::<i64>()
                        .unwrap();
                    match (caller, link.as_str()) {
                        (HEAD, "unit:10" | "unit:11") => {
                            (StatusCode::OK, Json(json!({ "writable": true })))
                        }
                        _ => (StatusCode::FORBIDDEN, Json(json!({ "code": "forbidden" }))),
                    }
                },
            ),
        )
        .route(
            "/callers/check",
            axum::routing::post(|Json(ask): Json<serde_json::Value>| async move {
                let known = ask["key"] == "sk-bmo-service";
                let holds = known
                    && ask["object"] == "app-a/row:*"
                    && ask.get("for").is_none_or(|person| person == "user:2");
                Json(json!({ "caller": known.then_some("unit-b"), "holds": holds }))
            }),
        )
        .route(
            "/units/{unit}/subtree",
            get(|| async { Json(json!({ "units": [{ "id": 10 }, { "id": 11 }] })) }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    Chain::new(&address, "token", "app-a", Duration::from_secs(5))
}

#[tokio::test]
async fn a_row_is_reached_by_its_person_and_its_units_heads_alone() {
    let chain = stand().await;
    let mut head = Reach::new(&chain, KEY, Acting::Person(HEAD));
    let mut member = Reach::new(&chain, KEY, Acting::Person(MEMBER));
    let mut platform = Reach::new(&chain, KEY, Acting::Service);

    assert!(
        head.writes(&Owner::unit(11)).await.unwrap(),
        "a head writes the unit below"
    );
    assert!(!member.writes(&Owner::unit(10)).await.unwrap());
    assert!(
        member.writes(&Owner::account(MEMBER)).await.unwrap(),
        "one's own row"
    );
    assert!(
        !head
            .writes(&Owner::columns(Some(MEMBER), Some(10)))
            .await
            .unwrap(),
        "the account column makes the row the person's, whatever the unit says"
    );
    assert!(
        !head.reads(&Owner::platform()).await.unwrap(),
        "the platform's row is the platform's"
    );
    assert!(platform.writes(&Owner::platform()).await.unwrap());

    let shared = Owner::account(HEAD).designating([MEMBER]);
    assert!(
        member.reads(&shared).await.unwrap(),
        "a designation reaches a read"
    );
    assert!(!member.writes(&shared).await.unwrap(), "and never a change");

    let refused = member
        .require_write(&Owner::unit(10), "the shelf s1")
        .await
        .unwrap_err();
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    assert!(
        refused
            .refusal
            .who_may
            .as_deref()
            .unwrap()
            .contains("unit 10")
    );
    assert!(refused.refusal.next.is_some());
}

#[tokio::test]
async fn a_list_is_narrowed_to_its_owner_parameters() {
    let chain = stand().await;
    let below = Narrowing {
        unit: Some("10".into()),
        unit_subtree: Some("true".into()),
        ..Narrowing::default()
    };
    let mut reach = Reach::listed(&chain, KEY, Acting::Person(HEAD), &below)
        .await
        .unwrap();
    assert_eq!(reach.scope(), &Scope::Units(vec![10, 11]));
    let rows = vec![
        Owner::unit(10),
        Owner::unit(11),
        Owner::unit(12),
        Owner::account(HEAD),
    ];
    let kept = reach.keep(rows, Clone::clone).await.unwrap();
    assert_eq!(kept, vec![Owner::unit(10), Owner::unit(11)]);

    let one = Narrowing {
        unit: Some("10".into()),
        ..Narrowing::default()
    };
    let reach = Reach::listed(&chain, KEY, Acting::Person(HEAD), &one)
        .await
        .unwrap();
    assert_eq!(reach.scope(), &Scope::Units(vec![10]));

    let another = Narrowing {
        owner_account: Some(HEAD.to_string()),
        ..Narrowing::default()
    };
    let refused = Reach::listed(&chain, KEY, Acting::Person(MEMBER), &another)
        .await
        .err()
        .expect("another person's account is refused");
    assert_eq!(refused.status, StatusCode::FORBIDDEN);

    let unheaded = Reach::listed(&chain, KEY, Acting::Person(MEMBER), &one)
        .await
        .err()
        .expect("refused");
    assert_eq!(unheaded.status, StatusCode::FORBIDDEN);

    let both = Narrowing {
        owner_account: Some("1".into()),
        unit: Some("10".into()),
        unit_subtree: None,
    };
    let refused = Reach::listed(&chain, KEY, Acting::Service, &both)
        .await
        .err()
        .expect("refused");
    assert_eq!(refused.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn an_account_service_that_does_not_answer_allows_nothing() {
    let silent = Chain::new("http://127.0.0.1:9", "", "app-a", Duration::from_secs(1));
    let mut reach = Reach::new(&silent, KEY, Acting::Person(HEAD));
    let refused = reach.writes(&Owner::unit(10)).await.unwrap_err();
    assert_eq!(refused.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(refused.refusal.code, "access-unchecked");

    let unnamed = Chain::new("", "", "app-a", Duration::from_secs(1));
    let mut reach = Reach::new(&unnamed, KEY, Acting::Person(HEAD));
    assert!(
        !reach.writes(&Owner::unit(10)).await.unwrap(),
        "no service named allows nothing"
    );
}

#[tokio::test]
async fn a_call_acts_for_the_unit_or_the_person_the_account_service_holds_it_for_and_for_no_one_else()
 {
    let chain = stand().await;
    let of = |key, object, person| {
        let chain = &chain;
        async move {
            Acting::of_caller(chain, key, "editor", object, person)
                .await
                .unwrap()
        }
    };

    assert_eq!(
        of("sk-bmo-service", "app-a/row:*", None).await,
        Some(Acting::Service)
    );
    assert_eq!(
        of("sk-bmo-service", "app-a/row:*", Some(2)).await,
        Some(Acting::Person(2)),
        "acting for a person is no more than that person"
    );
    assert_eq!(of("sk-bmo-service", "app-a/row:*", Some(3)).await, None);
    assert_eq!(of("sk-bmo-service", "app-a/other:*", None).await, None);
    assert_eq!(of("sk-bmo-unknown", "app-a/row:*", None).await, None);

    let unnamed = Chain::new("", "token", "app-a", Duration::from_secs(1));
    assert!(
        Acting::of_caller(&unnamed, "sk-bmo-service", "editor", "app-a/row:*", None)
            .await
            .is_err()
    );
}
