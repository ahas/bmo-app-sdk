//! The pools a process opens on its database, and how a statement prepared before the database's shape
//! moved under them is prepared again.

use std::future::Future;
use std::str::FromStr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use sea_orm::{DatabaseConnection, DbErr, RuntimeErr, SqlxPostgresConnector};
use sqlx::ConnectOptions;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

// PostgreSQL's code for a prepared statement whose table moved under it: "cached plan must not
// change result type" once a column is added to what a `SELECT *` reads.
const PLAN_OUTLIVED: &str = "0A000";

// When this process last met a statement prepared on the database's shape before it moved.
static SHAPE_MOVED_AT: Mutex<Option<Instant>> = Mutex::new(None);

/// Whether an error is a statement prepared before the database's shape moved under it.
pub fn plan_outlived(error: &DbErr) -> bool {
    match error {
        DbErr::Query(RuntimeErr::SqlxError(sqlx::Error::Database(fault)))
        | DbErr::Exec(RuntimeErr::SqlxError(sqlx::Error::Database(fault))) => {
            fault.code().is_some_and(|code| code == PLAN_OUTLIVED)
        }
        _ => false,
    }
}

/// Marks every connection this process opened until now as prepared on the shape before: each is
/// closed as it is next handed out, and its prepared statements with it.
pub fn shape_moved() {
    *SHAPE_MOVED_AT
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Instant::now());
}

// Whether a connection of this age was opened before the last mark.
fn opened_before_move(age: Duration) -> bool {
    SHAPE_MOVED_AT
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .is_some_and(|at| at.elapsed() <= age)
}

/// A pool of at most `max` connections, which never hands out a connection opened before the database's
/// shape last moved under this process. It sets no idle or lifetime limit of its own.
pub fn pool(max: u32) -> PgPoolOptions {
    PgPoolOptions::new()
        .max_connections(max)
        .before_acquire(|_, meta| Box::pin(async move { Ok(!opened_before_move(meta.age)) }))
}

fn options(address: &str) -> Result<PgConnectOptions, sqlx::Error> {
    Ok(PgConnectOptions::from_str(address)?.disable_statement_logging())
}

/// The database at a PostgreSQL address, through a pool `pool` built.
pub async fn connect(
    address: &str,
    pool: PgPoolOptions,
) -> Result<DatabaseConnection, sqlx::Error> {
    let pool = pool.connect_with(options(address)?).await?;

    Ok(SqlxPostgresConnector::from_sqlx_postgres_pool(pool))
}

/// The same, connecting nothing until the first statement asks.
pub fn connect_lazy(address: &str, pool: PgPoolOptions) -> Result<DatabaseConnection, sqlx::Error> {
    Ok(SqlxPostgresConnector::from_sqlx_postgres_pool(
        pool.connect_lazy_with(options(address)?),
    ))
}

/// Work on the database run once more where it met a statement prepared before the database's shape
/// moved, after marking the shape moved, so the second run stands on a connection that prepares it
/// afresh. A second run that fails too answers the first error: inside a transaction it can only
/// meet the transaction already aborted.
pub async fn replanned<T, F, Fut>(mut work: F) -> Result<T, DbErr>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, DbErr>>,
{
    match work().await {
        Err(error) if plan_outlived(&error) => {
            shape_moved();
            work().await.map_err(|_| error)
        }
        answer => answer,
    }
}
