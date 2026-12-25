//! The one way a statement is bound and run.

use sea_orm::{ConnectionTrait, DbBackend, DbErr, QueryResult, Statement, Value};

use crate::pool::replanned;

/// One statement with its values, read as PostgreSQL reads it, every number at its widest.
pub fn statement(sql: &str, values: Vec<Value>) -> Statement {
    Statement::from_sql_and_values(DbBackend::Postgres, sql, values.into_iter().map(widest))
}

// A number at the one width each kind is bound at. The driver prepares a text once per connection with
// the types its first values had, and a value of another width bound to it later is refused.
fn widest(value: Value) -> Value {
    match value {
        Value::TinyInt(n) => Value::BigInt(n.map(i64::from)),
        Value::SmallInt(n) => Value::BigInt(n.map(i64::from)),
        Value::Int(n) => Value::BigInt(n.map(i64::from)),
        Value::TinyUnsigned(n) => Value::BigInt(n.map(i64::from)),
        Value::SmallUnsigned(n) => Value::BigInt(n.map(i64::from)),
        Value::Unsigned(n) => Value::BigInt(n.map(i64::from)),
        Value::Float(n) => Value::Double(n.map(f64::from)),
        other => other,
    }
}

/// The one row a statement answers, or none.
pub async fn one<C: ConnectionTrait>(
    db: &C,
    sql: &str,
    values: Vec<Value>,
) -> Result<Option<QueryResult>, DbErr> {
    let statement = statement(sql, values);

    replanned(|| db.query_one(statement.clone())).await
}

/// Every row a statement answers.
pub async fn all<C: ConnectionTrait>(
    db: &C,
    sql: &str,
    values: Vec<Value>,
) -> Result<Vec<QueryResult>, DbErr> {
    let statement = statement(sql, values);

    replanned(|| db.query_all(statement.clone())).await
}

/// A statement run for what it writes: the rows it wrote.
pub async fn run<C: ConnectionTrait>(db: &C, sql: &str, values: Vec<Value>) -> Result<u64, DbErr> {
    let statement = statement(sql, values);

    Ok(replanned(|| db.execute(statement.clone()))
        .await?
        .rows_affected())
}
