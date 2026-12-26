//! [`Pool`]: a pool of connections to one database server.

use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use std::time::{Duration, Instant};

use navree_config::ConfigSection;
use navree_kernel::BoxFuture;
use navree_telemetry::Telemetry;

use crate::engine::driver::{DriverConn, DriverPool, DriverRow, Executed, RowStream};
use crate::engine::executor::ReportingStream;
use crate::engine::report::{Reporter, Timing};
use crate::engine::{Backend, DbError, Executor, Row, Statement, Transaction, TxOptions};
use crate::queries::Watchers;
use crate::{DbOptions, PoolStats};

/// Shards holding recently returned clean connections so back-to-back
/// statements skip SQLx's async return task and `before_acquire` allocation.
const PARK_SHARDS: usize = 8;

/// How long a clean connection may sit parked before going back to SQLx.
const PARK_TTL: Duration = Duration::from_secs(1);

/// How long a connection may go from statement to statement without passing
/// through SQLx, which is what replaces the ones past `max_lifetime_secs`.
/// Half the shortest lifetime a pool that parks may have.
const PARK_REUSE: Duration = Duration::from_secs(30);

/// A connection out of SQLx's pool: running a statement or a transaction, or
/// parked between two.
pub(crate) struct PooledConn {
    conn: DriverConn,
    /// When SQLx handed it out.
    since: Instant,
}

impl PooledConn {
    fn new(conn: DriverConn) -> PooledConn {
        PooledConn {
            conn,
            since: Instant::now(),
        }
    }
}

impl Deref for PooledConn {
    type Target = DriverConn;

    fn deref(&self) -> &DriverConn {
        &self.conn
    }
}

impl DerefMut for PooledConn {
    fn deref_mut(&mut self) -> &mut DriverConn {
        &mut self.conn
    }
}

struct ParkedConn {
    conn: PooledConn,
    /// On Tokio's clock, the one [`Sweep`] sleeps on.
    parked_at: tokio::time::Instant,
}

/// A pool of connections to one database server, opened with the settings
/// of a [`DbOptions`] (pool sizes and timeouts, SQLite pragmas, PostgreSQL
/// session settings and TLS, MySQL's session).
///
/// A [`Db`](crate::Db) holds one for its writer, one per read replica and
/// one for its direct connection; [`Db::pool`](crate::Db::pool) hands out
/// the writer's. Statements run through [`Executor`] (each on a connection
/// taken for it), transactions begin with [`begin`](Pool::begin). Cloning
/// shares the pool.
///
/// ```no_run
/// # async fn demo() -> Result<(), navree_db::DbError> {
/// use navree_db::{DbOptions, Executor, ExecutorExt, Pool, Statement};
///
/// let pool = Pool::connect(&DbOptions {
///     url: "postgres://navree:navree@127.0.0.1:5432/app".into(),
///     ..DbOptions::default()
/// })
/// .await?;
/// let version: String = pool.fetch_scalar(&Statement::text("SELECT version()")).await?;
/// # let _ = version;
/// # Ok(()) }
/// ```
#[derive(Clone)]
pub struct Pool {
    inner: Arc<PoolInner>,
}

pub(crate) struct PoolInner {
    driver: DriverPool,
    reporter: Reporter,
    /// Statements and transactions waiting for a connection.
    waiting: AtomicUsize,
    /// Whether clean connections are parked locally between back-to-back runs.
    park_enabled: bool,
    park_cursor: AtomicUsize,
    parked: [Mutex<Vec<ParkedConn>>; PARK_SHARDS],
    /// Whether a [`Sweep`] is looking after the parked connections.
    sweeping: AtomicBool,
    /// Whether [`Pool::close`] was called: nothing is parked from then on.
    closing: AtomicBool,
    /// The runtime the pool was opened on, for the connections given back
    /// where none is running.
    runtime: tokio::runtime::Handle,
    /// The server's MariaDB version, once asked.
    mariadb: tokio::sync::OnceCell<Option<(u16, u16)>>,
}

impl PoolInner {
    fn take_parked(&self) -> Option<PooledConn> {
        if !self.park_enabled || self.driver.is_closed() {
            return None;
        }
        let now = tokio::time::Instant::now();
        let start = self.park_cursor.fetch_add(1, Ordering::Relaxed) % PARK_SHARDS;
        for offset in 0..PARK_SHARDS {
            let shard = &self.parked[(start + offset) % PARK_SHARDS];
            let mut expired = Vec::new();
            let found = {
                let mut guard = shard.lock().unwrap_or_else(PoisonError::into_inner);
                let mut picked = None;
                while let Some(entry) = guard.pop() {
                    if entry.is_expired(now) {
                        expired.push(entry);
                    } else {
                        picked = Some(entry.conn);
                        break;
                    }
                }
                picked
            };
            self.release(expired);
            if found.is_some() {
                return found;
            }
        }
        None
    }

    /// Parks `conn` for the next statement, or gives it back to SQLx when
    /// someone waits for one, the pool closes, or it is due a look at its
    /// lifetime.
    pub(crate) fn return_clean(self: &Arc<Self>, conn: PooledConn) {
        if !self.park_enabled
            || self.driver.is_closed()
            || conn.depth() != 0
            || conn.since.elapsed() >= PARK_REUSE
            || self.waiting.load(Ordering::SeqCst) > 0
        {
            drop(conn);
            return;
        }
        let index = self.park_cursor.load(Ordering::Relaxed) % PARK_SHARDS;
        {
            let mut guard = self.parked[index]
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            guard.push(ParkedConn {
                conn,
                parked_at: tokio::time::Instant::now(),
            });
        }
        // Each of these is set before its side looks at the parked
        // connections, so one of the two sees this one.
        if self.waiting.load(Ordering::SeqCst) > 0 {
            drop(self.take_parked());
        }
        if self.closing.load(Ordering::SeqCst) || self.driver.is_closed() {
            self.clear_parked();
        }
        self.sweep();
    }

    fn parked_len(&self) -> usize {
        if !self.park_enabled {
            return 0;
        }
        self.parked
            .iter()
            .map(|shard| shard.lock().unwrap_or_else(PoisonError::into_inner).len())
            .sum()
    }

    fn clear_parked(&self) {
        self.release_parked(|_| true);
    }

    /// Gives the parked connections `due` picks back to SQLx.
    fn release_parked(&self, due: impl Fn(&ParkedConn) -> bool) {
        if !self.park_enabled {
            return;
        }
        let mut released = Vec::new();
        for shard in &self.parked {
            let mut guard = shard.lock().unwrap_or_else(PoisonError::into_inner);
            released.extend(guard.extract_if(.., |entry| due(entry)));
        }
        self.release(released);
    }

    /// Gives `conns` back to SQLx. It spawns a task for each, on the pool's
    /// own runtime when none is running here (a pool dropped after its
    /// runtime ended, say, which then drops the connections).
    fn release(&self, conns: Vec<ParkedConn>) {
        if conns.is_empty() {
            return;
        }
        let _runtime = tokio::runtime::Handle::try_current()
            .is_err()
            .then(|| self.runtime.enter());
        drop(conns);
    }

    /// Sees to it that parked connections go back to SQLx once they expire,
    /// also when no statement comes to look at them: SQLx then closes the
    /// ones unused for `idle_timeout_secs`.
    fn sweep(self: &Arc<Self>) {
        if self.sweeping.load(Ordering::SeqCst) || self.sweeping.swap(true, Ordering::SeqCst) {
            return;
        }
        let sweep = Sweep(Arc::downgrade(self));
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => runtime.spawn(sweep.run()),
            Err(_) => self.runtime.spawn(sweep.run()),
        };
    }
}

impl Drop for PoolInner {
    fn drop(&mut self) {
        self.clear_parked();
    }
}

impl ParkedConn {
    fn is_expired(&self, now: tokio::time::Instant) -> bool {
        now.saturating_duration_since(self.parked_at) >= PARK_TTL
    }
}

/// The task that releases expired parked connections, alive while there are
/// parked ones. It holds no pool open.
struct Sweep(Weak<PoolInner>);

impl Sweep {
    async fn run(self) {
        loop {
            tokio::time::sleep(PARK_TTL).await;
            let Some(pool) = self.0.upgrade() else {
                return;
            };
            let now = tokio::time::Instant::now();
            pool.release_parked(|entry| entry.is_expired(now));
            if pool.parked_len() == 0 {
                drop(self);
                // One parked just before that found a sweep running.
                if pool.parked_len() > 0 {
                    pool.sweep();
                }
                return;
            }
        }
    }
}

impl Drop for Sweep {
    /// Also when its runtime ends first: the next connection parked starts
    /// another.
    fn drop(&mut self) {
        if let Some(pool) = self.0.upgrade() {
            pool.sweeping.store(false, Ordering::SeqCst);
        }
    }
}

impl Pool {
    /// Opens a pool for `options.url` (its scheme picks the backend) with
    /// the settings of `options`. Statements are reported to `tracing`
    /// only; a [`Db`](crate::Db) also reports them to its listeners and
    /// telemetry.
    pub async fn connect(options: &DbOptions) -> Result<Pool, DbError> {
        options.validate().map_err(|problems| {
            DbError::new(
                crate::ErrorKind::Connect,
                format!("invalid database options: {problems}"),
            )
        })?;
        let reporter = Reporter::new(
            Arc::new(Watchers::new(Arc::from(crate::DEFAULT_CONNECTION))),
            Telemetry::disabled(),
            &options.url,
            options,
        );
        Pool::open(&options.url, options, reporter).await
    }

    /// Opens a pool at `url` with the settings of `options`, reporting to
    /// `reporter`.
    pub(crate) async fn open(
        url: &str,
        options: &DbOptions,
        reporter: Reporter,
    ) -> Result<Pool, DbError> {
        let driver = DriverPool::open(url, options).await.map_err(|error| {
            let message = crate::db::connect_message(url, error.message());
            error.with_message(message)
        })?;
        let park_enabled = !options.test_before_acquire
            && driver.backend() != Backend::Sqlite
            && (options.idle_timeout_secs == 0 || options.idle_timeout_secs > 1)
            && (options.max_lifetime_secs == 0 || options.max_lifetime_secs > 60);
        let pool = Pool {
            inner: Arc::new(PoolInner {
                driver,
                reporter,
                waiting: AtomicUsize::new(0),
                park_enabled,
                park_cursor: AtomicUsize::new(0),
                parked: std::array::from_fn(|_| Mutex::new(Vec::new())),
                sweeping: AtomicBool::new(false),
                closing: AtomicBool::new(false),
                runtime: tokio::runtime::Handle::current(),
                mariadb: tokio::sync::OnceCell::new(),
            }),
        };
        // A MySQL or MariaDB server says which it is now, while the pool has
        // connections to spare. Asked later, inside a unit of work that holds
        // a connection (the ORM asks before its first statement), the question
        // would take a second one, and with every connection held by such a
        // unit of work none would come.
        pool.mariadb_version().await?;
        Ok(pool)
    }

    #[cfg(feature = "sqlite")]
    pub(crate) fn driver(&self) -> &DriverPool {
        &self.inner.driver
    }

    /// Whether `self` and `other` are the same pool.
    pub fn same_pool(&self, other: &Pool) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }

    /// Connections open, idle, and the most the pool opens.
    pub fn stats(&self) -> PoolStats {
        let (size, idle, max) = self.inner.driver.stats();
        PoolStats {
            size,
            idle: idle
                .saturating_add(self.inner.parked_len())
                .min(size as usize),
            max,
            waiting: self.inner.waiting.load(Ordering::Relaxed),
        }
    }

    /// The server's version as `(major, minor)` when it is MariaDB, else
    /// `None` (MySQL, PostgreSQL, SQLite). The server is asked once, when the
    /// pool opens, without reporting the question to listeners or the query
    /// log, and every clone of the pool remembers the answer.
    pub async fn mariadb_version(&self) -> Result<Option<(u16, u16)>, DbError> {
        if self.backend() != Backend::MySql {
            return Ok(None);
        }
        self.inner
            .mariadb
            .get_or_try_init(|| async {
                let mut conn = self.take_connection().await?;
                let result = conn.fetch_optional("SELECT VERSION()", &[]).await;
                let version = match result {
                    Ok(Some(row)) => {
                        let v = row.value(0);
                        self.inner.return_clean(conn);
                        v?
                    }
                    Ok(None) => {
                        self.inner.return_clean(conn);
                        crate::Value::Null(crate::Kind::String)
                    }
                    Err(error) => return Err(error),
                };
                Ok(match version {
                    crate::Value::String(text) => mariadb_version(&text),
                    _ => None,
                })
            })
            .await
            .copied()
    }

    /// Checks a connection with a round trip to the server.
    pub async fn ping(&self) -> Result<(), DbError> {
        let mut conn = self.take_connection().await?;
        let result = conn.ping().await;
        if result.is_ok() {
            self.inner.return_clean(conn);
        }
        result
    }

    /// Closes the pool: statements fail from then on. (A pool replaces a
    /// connection it lost by itself; there is no reconnecting by hand.)
    pub async fn close(&self) {
        self.inner.closing.store(true, Ordering::SeqCst);
        self.inner.clear_parked();
        self.inner.driver.close().await;
    }

    /// Whether the pool is closed.
    pub fn is_closed(&self) -> bool {
        self.inner.driver.is_closed()
    }

    /// Begins a transaction on a connection of its own.
    pub async fn begin(&self) -> Result<Transaction, DbError> {
        self.begin_with(TxOptions::default()).await
    }

    /// Begins a transaction with `options`.
    pub async fn begin_with(&self, options: TxOptions) -> Result<Transaction, DbError> {
        let reporter = &self.inner.reporter;
        let waited = Instant::now();
        let conn = match self.take_connection().await {
            Ok(conn) => conn,
            Err(error) => {
                let timing = Timing {
                    elapsed: Duration::ZERO,
                    wait: waited.elapsed(),
                };
                reporter.report_timed("BEGIN", &[], self.backend(), timing, true, None);
                return Err(error);
            }
        };
        Transaction::begin(
            conn,
            Arc::downgrade(&self.inner),
            reporter.clone(),
            options,
            waited.elapsed(),
        )
        .await
    }

    /// A connection from the pool, counted in [`PoolStats::waiting`] until it
    /// comes.
    async fn take_connection(&self) -> Result<PooledConn, DbError> {
        if let Some(conn) = self.inner.take_parked() {
            return Ok(conn);
        }
        let _waiting = Waiting::new(&*self.inner);
        if let Some(conn) = self.inner.take_parked() {
            return Ok(conn);
        }
        self.inner.driver.acquire().await.map(PooledConn::new)
    }

    /// Runs `op` for `statement` (rewritten for this backend), timing and
    /// reporting it without boxing an inner driver future.
    async fn run_op(&self, statement: &Statement, op: PoolOp) -> Result<PoolOut, DbError> {
        let backend = self.backend();
        let sql = statement.sql_for_backend(backend)?;
        let values = statement.values();
        let reporter = &self.inner.reporter;
        reporter.before(&sql);
        let waited = Instant::now();
        let mut conn = match self.take_connection().await {
            Ok(conn) => conn,
            Err(error) => {
                let timing = Timing {
                    elapsed: Duration::ZERO,
                    wait: waited.elapsed(),
                };
                reporter.report_timed(&sql, values, backend, timing, true, None);
                return Err(error);
            }
        };
        let wait = waited.elapsed();
        let started = Instant::now();
        let result = match op {
            PoolOp::Execute => conn.execute(&sql, values).await.map(PoolOut::Executed),
            PoolOp::FetchAll => conn.fetch_all(&sql, values).await.map(PoolOut::Rows),
            PoolOp::FetchOptional => conn.fetch_optional(&sql, values).await.map(PoolOut::Row),
        };
        let timing = Timing {
            elapsed: started.elapsed(),
            wait,
        };
        let rows = match &result {
            Ok(PoolOut::Executed(done)) => Some(done.rows_affected),
            Ok(PoolOut::Rows(rows)) => u64::try_from(rows.len()).ok(),
            Ok(PoolOut::Row(row)) => Some(u64::from(row.is_some())),
            Err(_) => None,
        };
        if result.is_ok() {
            self.inner.return_clean(conn);
        } else {
            drop(conn);
        }
        reporter.report_timed(&sql, values, backend, timing, result.is_err(), rows);
        result
    }
}

enum PoolOp {
    Execute,
    FetchAll,
    FetchOptional,
}

enum PoolOut {
    Executed(Executed),
    Rows(Vec<DriverRow>),
    Row(Option<DriverRow>),
}

/// Counts one in [`PoolStats::waiting`] while it lives. Connections that
/// come back meanwhile go to SQLx, where the wait is, instead of being
/// parked: take what is parked already after this.
struct Waiting<P: Deref<Target = PoolInner>>(P);

impl<P: Deref<Target = PoolInner>> Waiting<P> {
    fn new(pool: P) -> Waiting<P> {
        pool.waiting.fetch_add(1, Ordering::SeqCst);
        Waiting(pool)
    }
}

impl<P: Deref<Target = PoolInner>> Drop for Waiting<P> {
    fn drop(&mut self) {
        self.0.waiting.fetch_sub(1, Ordering::SeqCst);
    }
}

impl std::fmt::Debug for Pool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pool")
            .field("backend", &self.backend())
            .field("stats", &self.stats())
            .finish()
    }
}

/// `(major, minor)` of a MariaDB `VERSION()` (`11.4.2-MariaDB-log`), or
/// `None` for another server's.
fn mariadb_version(version: &str) -> Option<(u16, u16)> {
    if !version.to_ascii_lowercase().contains("mariadb") {
        return None;
    }
    let mut parts = version
        .split(|c: char| !c.is_ascii_digit())
        .map(|part| part.parse::<u16>().ok());
    match (parts.next().flatten(), parts.next().flatten()) {
        (Some(major), Some(minor)) => Some((major, minor)),
        // A MariaDB whose version cannot be read is taken as the oldest
        // one supported.
        _ => Some((10, 6)),
    }
}

impl Executor for Pool {
    fn backend(&self) -> Backend {
        self.inner.driver.backend()
    }

    fn execute<'a>(&'a self, statement: &'a Statement) -> BoxFuture<'a, Result<Executed, DbError>> {
        Box::pin(async move {
            match self.run_op(statement, PoolOp::Execute).await? {
                PoolOut::Executed(done) => Ok(done),
                _ => unreachable!(),
            }
        })
    }

    fn fetch_all<'a>(
        &'a self,
        statement: &'a Statement,
    ) -> BoxFuture<'a, Result<Vec<Row>, DbError>> {
        Box::pin(async move {
            match self.run_op(statement, PoolOp::FetchAll).await? {
                PoolOut::Rows(rows) => Ok(rows.into_iter().map(Row::from_driver).collect()),
                _ => unreachable!(),
            }
        })
    }

    fn fetch_optional<'a>(
        &'a self,
        statement: &'a Statement,
    ) -> BoxFuture<'a, Result<Option<Row>, DbError>> {
        Box::pin(async move {
            match self.run_op(statement, PoolOp::FetchOptional).await? {
                PoolOut::Row(row) => Ok(row.map(Row::from_driver)),
                _ => unreachable!(),
            }
        })
    }

    fn fetch<'a>(&'a self, statement: &'a Statement) -> BoxFuture<'a, Result<RowStream, DbError>> {
        Box::pin(async move {
            let backend = self.backend();
            let statement = statement.for_backend(backend)?;
            self.inner.reporter.before(statement.sql());
            let connected = Arc::new(OnceLock::new());
            // Dropped with `on_connected`, whether or not a connection came.
            let waiting = Waiting::new(self.inner.clone());
            let parked = self.inner.take_parked().map(|parked| parked.conn);
            let on_connected = {
                let connected = connected.clone();
                Box::new(move || {
                    let _ = connected.set(Instant::now());
                    drop(waiting);
                })
            };
            let rows = self.inner.driver.fetch_stream(
                statement.sql().to_owned(),
                statement.values(),
                parked,
                on_connected,
            )?;
            Ok(ReportingStream::new(
                rows,
                self.inner.reporter.clone(),
                backend,
                &statement,
                Some(connected),
            )
            .boxed())
        })
    }

    fn execute_script<'a>(&'a self, sql: &'a str) -> BoxFuture<'a, Result<Executed, DbError>> {
        Box::pin(async move {
            let backend = self.backend();
            let reporter = &self.inner.reporter;
            reporter.before(sql);
            let waited = Instant::now();
            let mut conn = match self.take_connection().await {
                Ok(conn) => conn,
                Err(error) => {
                    let timing = Timing {
                        elapsed: Duration::ZERO,
                        wait: waited.elapsed(),
                    };
                    reporter.report_timed(sql, &[], backend, timing, true, None);
                    return Err(error);
                }
            };
            let wait = waited.elapsed();
            let started = Instant::now();
            let result = conn.execute_script(sql).await;
            let timing = Timing {
                elapsed: started.elapsed(),
                wait,
            };
            if result.is_ok() {
                self.inner.return_clean(conn);
            } else {
                drop(conn);
            }
            reporter.report_timed(
                sql,
                &[],
                backend,
                timing,
                result.is_err(),
                result.as_ref().ok().map(|done| done.rows_affected),
            );
            result
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_mariadb_versions() {
        assert_eq!(mariadb_version("11.4.13-MariaDB-ubu2404"), Some((11, 4)));
        assert_eq!(mariadb_version("10.6.28-MariaDB-log"), Some((10, 6)));
        assert_eq!(mariadb_version("8.4.11"), None);
        assert_eq!(mariadb_version("MariaDB"), Some((10, 6)));
    }
}
