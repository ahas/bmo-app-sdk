//! The scratch databases: a template migrated once, its copies and blanks, the drop, and the sweep of what a
//! dead process left.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bmo_app_testing::postgres::{
    Databases, FRESH, Holder, Refusals, Statement, address_of, create, drop_apart, holders, server,
};
use sqlx::{Connection as _, Executor, PgConnection};

static COPIED: Databases = Databases::new("sdk_copy_tmpl_", "sdk_copy_copy_");
static SWEPT: Databases =
    Databases::new("sdk_sweep_tmpl_", "sdk_sweep_copy_").formerly(&["sdk_former_copy_"]);
static REMADE: Databases = Databases::new("sdk_remade_tmpl_", "sdk_remade_copy_");
static BROKEN: Databases = Databases::new("sdk_broken_tmpl_", "sdk_broken_copy_");

async fn standing(names: &[&str]) -> Vec<String> {
    let mut admin = server().await.expect("the server answers");
    let mut found: Vec<String> =
        sqlx::query_scalar("SELECT datname::text FROM pg_database WHERE datname = ANY($1)")
            .bind(names)
            .fetch_all(&mut admin)
            .await
            .expect("the databases are listed");

    admin.close().await.expect("closed");
    found.sort();
    found
}

#[tokio::test]
async fn a_copy_holds_what_the_migration_made_once_and_a_blank_holds_nothing() {
    static MIGRATIONS: AtomicUsize = AtomicUsize::new(0);
    let migrate = |name: String| async move {
        MIGRATIONS.fetch_add(1, Ordering::SeqCst);
        let mut db = PgConnection::connect(&address_of(&name))
            .await
            .expect("the template answers");
        db.execute("CREATE TABLE made (id int)")
            .await
            .expect("migrated");
        db.close().await.expect("closed");
    };
    let held = "SELECT to_regclass('made') IS NOT NULL";

    let first = COPIED.copy(migrate).await;
    let second = COPIED.copy(migrate).await;
    let blank = COPIED.blank().await;

    assert_eq!(MIGRATIONS.load(Ordering::SeqCst), 1);
    for (name, holds) in [(&first, true), (&second, true), (&blank, false)] {
        let mut db = PgConnection::connect(&address_of(name))
            .await
            .expect("it answers");
        let found: bool = sqlx::query_scalar(held)
            .fetch_one(&mut db)
            .await
            .expect("read");
        assert_eq!(found, holds, "{name}");
        db.close().await.expect("closed");
    }

    for name in [&first, &second, &blank] {
        drop_apart(name.clone(), None).expect("dropped");
    }
    assert!(standing(&[&first, &second, &blank]).await.is_empty());
}

#[tokio::test]
async fn the_sweep_drops_only_this_harness_s_databases_that_nobody_holds() {
    // No process runs under the largest id; this one runs under its own.
    let gone = u32::MAX;
    let living = std::process::id();
    let dead_copy = format!("sdk_sweep_copy_{gone}_0");
    let dead_template = format!("sdk_sweep_tmpl_{gone}");
    let dead_former = format!("sdk_former_copy_{gone}_0");
    let held = format!("sdk_sweep_copy_{gone}_1");
    let living_copy = format!("sdk_sweep_copy_{living}_{gone}");
    let elsewhere = format!("sdk_elsewhere_copy_{gone}_0");
    let all = [
        &dead_copy,
        &dead_template,
        &dead_former,
        &held,
        &living_copy,
        &elsewhere,
    ]
    .map(String::as_str);
    let mut admin = server().await.expect("the server answers");

    for name in all {
        drop_apart(name.to_owned(), None).expect("cleared");
        create(&mut admin, name, FRESH).await.expect("made");
    }
    admin.close().await.expect("closed");

    let session = PgConnection::connect(&address_of(&held))
        .await
        .expect("it answers");
    SWEPT.sweep().await;

    let mut kept = vec![held.clone(), living_copy.clone(), elsewhere.clone()];
    kept.sort();
    assert_eq!(standing(&all).await, kept);

    session.close().await.expect("closed");
    for name in kept {
        drop_apart(name, None).expect("dropped");
    }
}

async fn failure(copy: impl Future<Output = String> + Send + 'static) -> String {
    let panic = tokio::spawn(copy)
        .await
        .expect_err("the copy fails")
        .into_panic();

    *panic.downcast::<String>().expect("the failure says why")
}

// The rest between tries passes on the paused clock.
#[tokio::test(start_paused = true)]
async fn a_preparation_that_failed_midway_is_made_anew_by_the_next_copy() {
    static HELD: Mutex<Option<PgConnection>> = Mutex::new(None);

    failure(REMADE.copy(|name| async move {
        let mut db = PgConnection::connect(&address_of(&name))
            .await
            .expect("the template answers");
        db.execute("CREATE TABLE halfway (id int)")
            .await
            .expect("made");
        *HELD.lock().expect("held") = Some(db);
        panic!("the migration stops midway");
    }))
    .await;

    let copy = REMADE
        .copy(|name| async move {
            let mut db = PgConnection::connect(&address_of(&name))
                .await
                .expect("the template answers");
            db.execute("CREATE TABLE made (id int)")
                .await
                .expect("migrated");
            db.close().await.expect("closed");
        })
        .await;

    let mut db = PgConnection::connect(&address_of(&copy))
        .await
        .expect("it answers");
    let found: (bool, bool) = sqlx::query_as(
        "SELECT to_regclass('made') IS NOT NULL, to_regclass('halfway') IS NOT NULL",
    )
    .fetch_one(&mut db)
    .await
    .expect("read");
    assert_eq!(found, (true, false));

    db.close().await.expect("closed");
    drop_apart(copy, None).expect("dropped");
}

#[tokio::test(start_paused = true)]
async fn a_template_that_cannot_be_prepared_fails_every_copy_with_the_first_reason() {
    static TRIES: AtomicUsize = AtomicUsize::new(0);

    for _ in 0..7 {
        let said = failure(BROKEN.copy(|_| async {
            let attempt = TRIES.fetch_add(1, Ordering::SeqCst);
            panic!("broken migration, attempt {attempt}");
        }))
        .await;

        assert!(said.contains("broken migration, attempt 0"), "{said}");
    }

    assert_eq!(TRIES.load(Ordering::SeqCst), 5);
}

// Whether a fourth refusal with the same holders is still tried again.
fn waited_for(statement: Statement, holders: &[Holder]) -> bool {
    let mut refusals = Refusals::new(statement);

    (0..4).all(|_| refusals.take(sqlx::Error::PoolClosed, holders).is_ok())
}

#[test]
fn only_holders_that_leave_by_themselves_are_waited_for() {
    // An autovacuum worker as a role without the right to read statistics sees it.
    let worker = || Holder::default();
    let ours = || Holder {
        role: Some("suite".to_owned()),
        own: true,
        ..Holder::default()
    };
    let foreign = || Holder {
        role: Some("another".to_owned()),
        ..Holder::default()
    };

    for statement in [Statement::Copy, Statement::Drop] {
        assert!(waited_for(statement, &[worker()]), "{statement:?}");
        assert!(!waited_for(statement, &[foreign()]), "{statement:?}");
        assert!(
            !waited_for(statement, &[worker(), foreign()]),
            "{statement:?}"
        );
        assert!(!waited_for(statement, &[]), "{statement:?}");
    }
    assert!(waited_for(Statement::Drop, &[ours(), worker()]));
    assert!(!waited_for(Statement::Copy, &[ours()]));
}

#[tokio::test]
async fn a_session_on_a_database_is_found_by_the_template_clause_that_names_it() {
    static HELD: Databases = Databases::new("sdk_held_tmpl_", "sdk_held_copy_");

    let name = HELD.blank().await;
    let mut session = PgConnection::connect(&address_of(&name))
        .await
        .expect("it answers");
    let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(&mut session)
        .await
        .expect("read");
    let mut admin = server().await.expect("the server answers");

    for clause in [format!("\"{name}\""), format!("{name} ENCODING 'UTF8'")] {
        let found = holders(&mut admin, &clause).await.expect("read");

        // An autovacuum worker may be there as well.
        assert!(
            found.iter().any(|holder| holder.pid == pid && holder.own),
            "{found:?}"
        );
    }

    admin.close().await.expect("closed");
    session.close().await.expect("closed");
    drop_apart(name, None).expect("dropped");
}
