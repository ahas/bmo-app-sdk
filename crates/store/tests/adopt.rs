//! The record of an earlier release taken as it stands: whole, partial, foreign and absent.

use bmo_app_store::{adopt, all};

use crate::support::Scratch;

const TABLE: &str = "record";
const BEFORE: [&str; 2] = ["m1", "m2"];
const CREATE: &str = "CREATE TABLE record (version text, applied_at bigint)";

async fn held(scratch: &Scratch) -> Vec<String> {
    all(
        &scratch.db,
        "SELECT version FROM record ORDER BY version",
        vec![],
    )
    .await
    .expect("the record reads")
    .iter()
    .map(|row| row.try_get::<String>("", "version").expect("a version"))
    .collect()
}

async fn adopted(scratch: &Scratch) -> Result<(), String> {
    adopt(&scratch.db, TABLE, &BEFORE, "baseline")
        .await
        .map_err(|error| error.to_string())
}

#[tokio::test]
async fn a_whole_record_is_rewritten_to_name_the_baseline_alone() {
    let scratch = Scratch::with(&[CREATE, "INSERT INTO record VALUES ('m2', 0), ('m1', 0)"]).await;

    adopted(&scratch).await.expect("adopted");

    assert_eq!(held(&scratch).await, ["baseline"]);
}

#[tokio::test]
async fn a_partial_record_is_refused_and_left() {
    let scratch = Scratch::with(&[CREATE, "INSERT INTO record VALUES ('m1', 0)"]).await;

    let refused = adopted(&scratch)
        .await
        .expect_err("short of the last release");

    assert!(refused.contains("only through m1;"), "{refused}");
    assert_eq!(held(&scratch).await, ["m1"]);
}

#[tokio::test]
async fn a_record_naming_anything_else_is_left() {
    let scratch =
        Scratch::with(&[CREATE, "INSERT INTO record VALUES ('m1', 0), ('other', 0)"]).await;

    adopted(&scratch).await.expect("left to the migrator");

    assert_eq!(held(&scratch).await, ["m1", "other"]);
}

#[tokio::test]
async fn a_database_with_no_record_is_left() {
    let scratch = Scratch::with(&[]).await;

    adopted(&scratch).await.expect("left to the migrator");
}
