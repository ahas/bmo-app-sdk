//! A statement prepared before the schema moved under it.

use std::cell::Cell;

use bmo_app_store::sea_orm::{DbErr, TransactionTrait};
use bmo_app_store::{all, one, plan_outlived, replanned, run};

use crate::support::Scratch;

mod store {
    bmo_app_store::fault!("the test's database");
}

// The mark a stale plan leaves stands for the whole process and closes every connection opened before it,
// so these tests take turns rather than close each other's.
static ONE_AT_A_TIME: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[tokio::test]
async fn a_statement_whose_plan_the_schema_outlived_runs_once_more() {
    let _lock = ONE_AT_A_TIME.lock().await;
    let scratch = Scratch::with(&[
        "CREATE TABLE held (id bigint)",
        "INSERT INTO held VALUES (1)",
    ])
    .await;
    let read = "SELECT * FROM held";

    assert_eq!(all(&scratch.db, read, vec![]).await.expect("read").len(), 1);
    run(&scratch.db, "ALTER TABLE held ADD COLUMN more text", vec![])
        .await
        .expect("altered");

    assert_eq!(
        all(&scratch.db, read, vec![])
            .await
            .expect("read again")
            .len(),
        1
    );
}

#[tokio::test]
async fn a_transaction_that_met_the_old_plan_fails_alone() {
    let _lock = ONE_AT_A_TIME.lock().await;
    let scratch = Scratch::with(&[
        "CREATE TABLE held (id bigint)",
        "INSERT INTO held VALUES (1)",
    ])
    .await;
    let read = "SELECT * FROM held";

    assert!(
        one(&scratch.db, read, vec![])
            .await
            .expect("read")
            .is_some()
    );
    run(&scratch.db, "ALTER TABLE held ADD COLUMN more text", vec![])
        .await
        .expect("altered");

    let transaction = scratch.db.begin().await.expect("a transaction opens");
    assert!(one(&transaction, read, vec![]).await.is_err());
    transaction.rollback().await.expect("rolled back");

    assert!(
        one(&scratch.db, read, vec![])
            .await
            .expect("read again")
            .is_some()
    );
}

#[tokio::test]
async fn every_number_is_bound_at_its_widest() {
    let scratch = Scratch::with(&["CREATE TABLE held (id bigint, place bigint)"]).await;
    let insert = "INSERT INTO held VALUES ($1, $2)";

    // The same text bound first with a 64-bit number and then with a narrower one.
    run(&scratch.db, insert, vec![1_i64.into(), 1_i64.into()])
        .await
        .expect("written");
    run(&scratch.db, insert, vec![1_i32.into(), 2_u16.into()])
        .await
        .expect("written again");

    let rows = all(
        &scratch.db,
        "SELECT place FROM held WHERE id = $1",
        vec![1_i8.into()],
    )
    .await
    .expect("read");

    assert_eq!(rows.len(), 2);
}

#[tokio::test]
async fn any_other_error_does_not() {
    let scratch = Scratch::with(&[]).await;
    let runs = Cell::new(0);

    let failed = replanned(|| {
        runs.set(runs.get() + 1);
        scratch.db_error()
    })
    .await
    .expect_err("no such table");

    assert_eq!(runs.get(), 1);
    assert!(!plan_outlived(&failed));
    // The store's own fault says whose database stopped.
    let fault = store::one(&scratch.db, "SELECT * FROM absent", vec![])
        .await
        .expect_err("no such table");
    assert!(
        fault.to_string().starts_with("the test's database: "),
        "{fault}"
    );
}

impl Scratch {
    async fn db_error(&self) -> Result<(), DbErr> {
        one(&self.db, "SELECT * FROM absent", vec![])
            .await
            .map(|_| ())
    }
}
