//! The fault a store answers, written into the store's own crate, since only its sentence differs.

/// Writes, where it is called, `Fault`, a store's own reason for stopping, opening a database error with
/// the words handed in (`"the archive's database"`), and `one`, `all` and `run` answering it.
#[macro_export]
macro_rules! fault {
    ($database:literal) => {
        /// Why work on the database stopped, in a sentence a caller can pass on.
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct Fault {
            pub detail: String,
        }

        impl Fault {
            pub fn new(detail: impl Into<String>) -> Self {
                Self {
                    detail: detail.into(),
                }
            }
        }

        impl ::std::fmt::Display for Fault {
            fn fmt(&self, out: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                out.write_str(&self.detail)
            }
        }

        impl ::std::error::Error for Fault {}

        impl ::std::convert::From<String> for Fault {
            fn from(detail: String) -> Self {
                Self::new(detail)
            }
        }

        impl ::std::convert::From<$crate::sea_orm::DbErr> for Fault {
            fn from(error: $crate::sea_orm::DbErr) -> Self {
                Self::new(format!(concat!($database, ": {}"), error))
            }
        }

        /// The one row a statement answers, or none.
        pub async fn one<C: $crate::sea_orm::ConnectionTrait>(
            db: &C,
            sql: &str,
            values: Vec<$crate::sea_orm::Value>,
        ) -> Result<Option<$crate::sea_orm::QueryResult>, Fault> {
            Ok($crate::one(db, sql, values).await?)
        }

        /// Every row a statement answers.
        pub async fn all<C: $crate::sea_orm::ConnectionTrait>(
            db: &C,
            sql: &str,
            values: Vec<$crate::sea_orm::Value>,
        ) -> Result<Vec<$crate::sea_orm::QueryResult>, Fault> {
            Ok($crate::all(db, sql, values).await?)
        }

        /// A statement run for what it writes.
        pub async fn run<C: $crate::sea_orm::ConnectionTrait>(
            db: &C,
            sql: &str,
            values: Vec<$crate::sea_orm::Value>,
        ) -> Result<u64, Fault> {
            Ok($crate::run(db, sql, values).await?)
        }
    };
}
