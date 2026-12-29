//! Databases of a test's own on the suite's PostgreSQL server (`docs/testing.md`).

use std::any::Any;
use std::future::Future;
use std::panic::{self, AssertUnwindSafe};
use std::path::Path;
use std::pin::Pin;
use std::str::FromStr;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::task::Poll;
use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgConnection};
use sqlx::{Connection as _, Executor};
use tokio::sync::OnceCell;

/// What a database holding nothing is made from, as the `TEMPLATE` clause of [`create`].
pub const FRESH: &str = "template0 ENCODING 'UTF8' LC_COLLATE 'C' LC_CTYPE 'C'";

// How many times a drop ends the database's sessions and tries again before it gives up.
const DROP_ATTEMPTS: usize = 3;

// How many times a process tries to prepare its template, and the rest before each try after a failure.
const PREPARE_ATTEMPTS: u32 = 5;
const PREPARE_REST: Duration = Duration::from_millis(500);

/// The suite's PostgreSQL server: the one `BMO_TEST_POSTGRES` names, and the testbed's own test server
/// where it names none. Panics where neither is there.
pub fn test_address() -> String {
    if let Ok(named) = std::env::var("BMO_TEST_POSTGRES")
        && !named.is_empty()
    {
        return named;
    }

    let directory = std::env::home_dir()
        .expect("a home directory")
        .join(".local/state/bmo-test-postgres/socket");
    let socket = directory.join(".s.PGSQL.5432");

    assert!(
        socket.exists(),
        "no test PostgreSQL server: {} is missing. Running the tests through bmo-testbed stands the server \
         up, or BMO_TEST_POSTGRES names another one.",
        socket.display()
    );

    format!("postgres:///bmo_test?host={}", directory.display())
}

/// The test server's address with `database` in place of its own.
pub fn address_of(database: &str) -> String {
    let mut address = url::Url::parse(&test_address()).expect("the test server's address is a URL");

    address.set_path(&format!("/{database}"));
    address.to_string()
}

/// A connection to the server's own database, which makes and drops the others.
pub async fn server() -> Result<PgConnection, sqlx::Error> {
    let options = PgConnectOptions::from_str(&test_address())?.database("postgres");

    PgConnection::connect_with(&options).await
}

/// Makes `database` from `template`, what follows `TEMPLATE` in the statement: a quoted name, or [`FRESH`].
pub async fn create(
    admin: &mut PgConnection,
    database: &str,
    template: &str,
) -> Result<(), sqlx::Error> {
    admin
        .execute(format!("CREATE DATABASE \"{database}\" TEMPLATE {template}").as_str())
        .await
        .map(|_| ())
}

/// Drops `database`. This role's own sessions on it are ended first, since a drop that forces every session
/// off needs the right to end other roles' processes, an autovacuum worker's among them, which the suite's
/// role need not hold; the plain drop then stops an autovacuum worker itself and waits for the ended
/// sessions to leave. A session that opened between the two is ended on the next attempt.
pub async fn drop_database(admin: &mut PgConnection, database: &str) -> Result<(), sqlx::Error> {
    let mut attempt = 1;

    loop {
        sqlx::query(
            "SELECT pg_terminate_backend(pid) FROM pg_stat_activity \
             WHERE datname = $1 AND pid <> pg_backend_pid() AND usename = current_user",
        )
        .bind(database)
        .execute(&mut *admin)
        .await?;

        match admin
            .execute(format!("DROP DATABASE IF EXISTS \"{database}\"").as_str())
            .await
        {
            Ok(_) => return Ok(()),
            Err(error) if attempt == DROP_ATTEMPTS => return Err(error),
            Err(_) => attempt += 1,
        }
    }
}

/// Whether process `id`, other than this one, is running on this machine. Where the process table cannot be
/// read every process counts as alive, so nothing is dropped on a guess.
pub fn lives(id: u32) -> bool {
    let table = Path::new("/proc");

    id != std::process::id()
        && (!table.join("self").exists() || table.join(id.to_string()).exists())
}

// Runs `work` on a runtime of its own on the calling thread.
fn run(work: impl Future<Output = ()>) {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime is built")
        .block_on(work);
}

/// Drops `database` on a runtime of its own on a thread of its own, since a guard dropped inside a test's
/// runtime may not block on it; why it still stands where it could not be dropped. With a `bound`, a drop
/// the server still holds past it goes on behind the caller, is said on the error stream and counts as made.
pub fn drop_apart(database: String, bound: Option<Duration>) -> Result<(), String> {
    let (told, heard) = mpsc::channel();
    let name = database.clone();

    std::thread::spawn(move || {
        run(async move {
            let dropped = async {
                let mut admin = server().await?;
                let dropped = drop_database(&mut admin, &database).await;
                let _ = admin.close().await;
                dropped
            };
            let _ = told.send(
                dropped
                    .await
                    .map_err(|error| format!("{database}: {error}")),
            );
        });
    });

    let heard = match bound {
        Some(bound) => heard.recv_timeout(bound),
        None => heard.recv().map_err(RecvTimeoutError::from),
    };

    match heard {
        Ok(dropped) => dropped,
        Err(RecvTimeoutError::Timeout) => {
            eprintln!("{name} is still being dropped; the drop goes on behind the test");
            Ok(())
        }
        Err(RecvTimeoutError::Disconnected) => Err(format!("{name}: the drop's thread panicked")),
    }
}

/// The databases one test harness makes, held in a static: a template migrated once a process, and copies of
/// it and blank databases handed by name. Before its first one a process drops what dead processes of this
/// harness left.
pub struct Databases {
    template: &'static str,
    copy: &'static str,
    former: &'static [&'static str],
    sweeps_behind: bool,
    copies: AtomicU32,
    made: OnceCell<String>,
    failures: AtomicU32,
    first_failure: OnceLock<String>,
    swept: OnceCell<()>,
}

impl Databases {
    /// A template's name is `template` and the process that made it; a copy's is `copy`, the process and a
    /// count.
    pub const fn new(template: &'static str, copy: &'static str) -> Self {
        Self {
            template,
            copy,
            former: &[],
            sweeps_behind: false,
            copies: AtomicU32::new(0),
            made: OnceCell::const_new(),
            failures: AtomicU32::new(0),
            first_failure: OnceLock::new(),
            swept: OnceCell::const_new(),
        }
    }

    /// Prefixes the harness made its databases under before, which the sweep drops as it drops its own.
    pub const fn formerly(mut self, prefixes: &'static [&'static str]) -> Self {
        self.former = prefixes;
        self
    }

    /// The sweep goes on a thread of its own that nothing waits for, so making a database never waits on a
    /// drop.
    pub const fn sweeping_behind(mut self) -> Self {
        self.sweeps_behind = true;
        self
    }

    /// The name of a new copy of this process's template, which `migrate` is handed by name until it has
    /// once succeeded, to make it what every copy holds and to close what it opened. Panics where the
    /// template cannot be prepared, saying the first failure's reason.
    pub async fn copy<Migrated: Future<Output = ()>>(
        &'static self,
        migrate: impl FnOnce(String) -> Migrated,
    ) -> String {
        let template = self
            .made
            .get_or_try_init(|| self.prepare(migrate))
            .await
            .unwrap_or_else(|failure| panic!("{failure}"));

        self.next(&format!("\"{template}\"")).await
    }

    // One try at the template, run by one caller at a time.
    async fn prepare<Migrated: Future<Output = ()>>(
        &'static self,
        migrate: impl FnOnce(String) -> Migrated,
    ) -> Result<String, String> {
        let name = format!("{}{}", self.template, std::process::id());
        let failures = self.failures.load(Ordering::SeqCst);

        if failures >= PREPARE_ATTEMPTS {
            return Err(format!(
                "the template {name} is given up after {failures} failures; the first: {}",
                self.first_failure.wait()
            ));
        }

        self.swept().await;

        if failures > 0 {
            tokio::time::sleep(PREPARE_REST).await;
        }

        let prepared = caught(Box::pin(async {
            let mut admin = server().await.expect("the test server answers");
            drop_database(&mut admin, &name)
                .await
                .expect("what an earlier try left is dropped");
            admin.close().await.expect("the server connection closes");

            made(&name, FRESH).await;
            migrate(name.clone()).await;
        }))
        .await;

        let Err(reason) = prepared else {
            return Ok(name);
        };
        let first = self.first_failure.get_or_init(|| reason.clone());

        self.failures.fetch_add(1, Ordering::SeqCst);

        Err(if *first == reason {
            format!("the template {name} is not prepared: {reason}")
        } else {
            format!("the template {name} is not prepared: {reason}; the first failure: {first}")
        })
    }

    /// The name of a new database with nothing in it, not even a migration's record.
    pub async fn blank(&'static self) -> String {
        self.next(FRESH).await
    }

    async fn next(&'static self, template: &str) -> String {
        self.swept().await;

        let name = format!(
            "{}{}_{}",
            self.copy,
            std::process::id(),
            self.copies.fetch_add(1, Ordering::SeqCst)
        );

        made(&name, template).await;

        name
    }

    async fn swept(&'static self) {
        self.swept
            .get_or_init(|| async {
                if self.sweeps_behind {
                    // This process is making its own as the sweep runs.
                    std::thread::spawn(|| run(self.sweep()));
                } else {
                    // This process has made none yet, so a database under its id is a dead one's.
                    self.clear(lives).await;
                }
            })
            .await;
    }

    /// Drops the templates and copies this role owns that no running process made, under this harness's
    /// prefixes. A database a client's session is on is left, so a run of another checkout's harness on the
    /// same server keeps its own. What cannot be dropped is named on the error stream and left to the next
    /// sweep.
    pub async fn sweep(&self) {
        self.clear(|id| id == std::process::id() || lives(id)).await;
    }

    async fn clear(&self, running: impl Fn(u32) -> bool) {
        let mut admin = match server().await {
            Ok(admin) => admin,
            Err(error) => {
                eprintln!("the scratch sweep reaches no test server: {error}");
                return;
            }
        };
        let unattended: Vec<String> = match sqlx::query_scalar(
            "SELECT datname::text FROM pg_database d WHERE pg_get_userbyid(datdba) = current_user \
             AND NOT EXISTS (SELECT 1 FROM pg_stat_activity a \
             WHERE a.datname = d.datname AND a.backend_type = 'client backend')",
        )
        .fetch_all(&mut admin)
        .await
        {
            Ok(names) => names,
            Err(error) => {
                eprintln!("the scratch sweep lists no databases: {error}");
                Vec::new()
            }
        };

        for name in unattended {
            if self.process_of(&name).is_none_or(&running) {
                continue;
            }

            if let Err(error) = drop_database(&mut admin, &name).await {
                eprintln!("the scratch sweep leaves {name}: {error}");
            }
        }

        let _ = admin.close().await;
    }

    // The process id a name carries, where it is one of this harness's: a prefix followed by the id alone
    // or by the id and a count.
    fn process_of(&self, name: &str) -> Option<u32> {
        let rest = [self.template, self.copy]
            .iter()
            .chain(self.former)
            .find_map(|prefix| name.strip_prefix(prefix))?;
        let (process, count) = rest.split_once('_').unwrap_or((rest, "0"));

        count.parse::<u32>().ok()?;
        process.parse().ok()
    }
}

// What `work` panicked with, where it did.
async fn caught(mut work: Pin<Box<impl Future<Output = ()>>>) -> Result<(), String> {
    std::future::poll_fn(move |context| {
        panic::catch_unwind(AssertUnwindSafe(|| work.as_mut().poll(context))).map_or_else(
            |payload| Poll::Ready(Err(said(payload.as_ref()))),
            |polled| polled.map(Ok),
        )
    })
    .await
}

fn said(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|said| (*said).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic that says nothing".to_owned())
}

async fn made(database: &str, template: &str) {
    let mut admin = server().await.expect("the test server answers");

    create(&mut admin, database, template)
        .await
        .expect("the database is made");
    admin.close().await.expect("the server connection closes");
}
