//! An install whose record names an earlier release's migrations, taken as it stands.

use sea_orm::{ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbErr, TransactionTrait};

use crate::statement::statement;

/// The versions the record of migrations `table` holds, in order, the table locked for the transaction;
/// none where no such table stands.
pub async fn held_versions(
    tx: &DatabaseTransaction,
    table: &'static str,
) -> Result<Option<Vec<String>>, DbErr> {
    let recorded = tx
        .query_one(statement(
            &format!("SELECT to_regclass('{table}') IS NOT NULL AS held"),
            vec![],
        ))
        .await?
        .map(|row| row.try_get::<bool>("", "held"))
        .transpose()?
        .unwrap_or(false);

    if !recorded {
        return Ok(None);
    }

    tx.execute_unprepared(&format!(r#"LOCK TABLE "{table}" IN EXCLUSIVE MODE"#))
        .await?;
    tx.query_all(statement(
        &format!(r#"SELECT "version" FROM "{table}" ORDER BY "version""#),
        vec![],
    ))
    .await?
    .into_iter()
    .map(|row| row.try_get::<String>("", "version"))
    .collect::<Result<Vec<_>, _>>()
    .map(Some)
}

/// A record naming every migration of `before`, the last release before 1.0.0, and nothing else is
/// rewritten to name `baseline` alone, touching no other table and no row; one naming only part of them is
/// refused. Any other record, and none at all, is left to the migrator.
pub async fn adopt(
    db: &DatabaseConnection,
    table: &'static str,
    before: &[&str],
    baseline: &str,
) -> Result<(), DbErr> {
    let tx = db.begin().await?;
    let Some(held) = held_versions(&tx, table).await? else {
        return Ok(());
    };

    if held.is_empty()
        || !held
            .iter()
            .all(|version| before.contains(&version.as_str()))
    {
        return Ok(());
    }

    if held.len() != before.len() {
        let reached = held.last().map_or("", String::as_str);

        return Err(DbErr::Migration(format!(
            "the database holds the migrations of a release before 1.0.0 only through {reached}; that \
             release's last migration runs first"
        )));
    }

    tx.execute_unprepared(&format!(r#"DELETE FROM "{table}""#))
        .await?;
    tx.execute(statement(
        &format!(
            r#"INSERT INTO "{table}" ("version", "applied_at") VALUES ($1, EXTRACT(EPOCH FROM now())::bigint)"#
        ),
        vec![baseline.into()],
    ))
    .await?;
    tx.commit().await
}
