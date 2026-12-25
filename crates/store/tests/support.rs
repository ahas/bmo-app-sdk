//! A blank database of a test's own.

use bmo_app_store::sea_orm::DatabaseConnection;
use bmo_app_store::{connect, pool, run};
use bmo_app_testing::postgres::{Databases, address_of, drop_apart};

static DATABASES: Databases = Databases::new("sdk_store_tmpl_", "sdk_store_copy_");

pub struct Scratch {
    name: String,
    pub db: DatabaseConnection,
}

impl Scratch {
    /// A blank database behind a pool of one connection, with `statements` run on it.
    pub async fn with(statements: &[&str]) -> Self {
        let name = DATABASES.blank().await;
        let db = connect(&address_of(&name), pool(1))
            .await
            .expect("the database answers");

        for sql in statements {
            run(&db, sql, vec![]).await.expect("the statement runs");
        }

        Self { name, db }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let dropped = drop_apart(std::mem::take(&mut self.name), None);

        if !std::thread::panicking() {
            dropped.expect("the scratch database is dropped");
        }
    }
}
