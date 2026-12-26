//! The connections a pool sets aside between statements: streams use them,
//! they follow the pool's timeouts, and they never keep a pool from closing
//! or outlive their runtime with a panic.

use std::time::{Duration, Instant};

use futures_util::StreamExt;
use navree_db::{DbError, DbOptions, ErrorKind, Executor, ExecutorExt, Pool, Statement};

use crate::support::Scratch;

/// Longer than any statement here takes, shorter than a pool's wait for a
/// connection (`connect_timeout_secs` times four).
const SOON: Duration = Duration::from_secs(3);

fn one() -> Statement {
    Statement::text("SELECT 1 AS one")
}

fn options(scratch: &Scratch, max_connections: u32) -> DbOptions {
    DbOptions {
        max_connections,
        min_connections: 0,
        connect_timeout_secs: 1,
        ..scratch.options.clone()
    }
}

/// Uses every connection of `pool` at once, so that each one sits unused
/// afterwards.
async fn use_every_connection(pool: &Pool) {
    let max = pool.stats().max as usize;
    let mut open = Vec::new();
    for _ in 0..max {
        open.push(pool.begin().await.unwrap());
    }
    for tx in open {
        tx.commit().await.unwrap();
    }
}

async fn stream(pool: &Pool) -> Result<usize, DbError> {
    let statement = one();
    let mut rows = pool.fetch(&statement).await?;
    let mut count = 0;
    while let Some(row) = rows.next().await {
        row?;
        count += 1;
    }
    Ok(count)
}

/// A streamed query runs on a connection that other statements left unused,
/// also when the pool has no other to give.
pub async fn streams_take_unused_connections(scratch: Scratch) {
    for max in [1, 3] {
        let pool = Pool::connect(&options(&scratch, max)).await.unwrap();
        for _ in 0..5 {
            use_every_connection(&pool).await;
            let started = Instant::now();
            let streams = (0..max).map(|_| stream(&pool));
            for rows in futures_util::future::join_all(streams).await {
                assert_eq!(rows.unwrap(), 1);
            }
            assert!(
                started.elapsed() < SOON,
                "a pool of {max} with nothing running: {:?}",
                started.elapsed()
            );
        }
        assert_eq!(pool.stats().waiting, 0);
        pool.close().await;
    }
}

/// A stream that gets no connection in time says so, and no longer counts as
/// waiting for one.
pub async fn streams_without_a_connection_stop_waiting(scratch: Scratch) {
    let pool = Pool::connect(&options(&scratch, 1)).await.unwrap();
    let tx = pool.begin().await.unwrap();
    let error = stream(&pool).await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::PoolTimeout, "{error}");
    assert_eq!(pool.stats().waiting, 0, "{:?}", pool.stats());
    tx.rollback().await.unwrap();
    assert_eq!(stream(&pool).await.unwrap(), 1);
    pool.close().await;
}

/// An unused connection closes after `idle_timeout_secs`, whatever ran on it
/// last.
pub async fn unused_connections_close_after_the_idle_timeout(scratch: Scratch) {
    let pool = Pool::connect(&DbOptions {
        idle_timeout_secs: 2,
        ..options(&scratch, 2)
    })
    .await
    .unwrap();
    use_every_connection(&pool).await;
    let started = Instant::now();
    while pool.stats().size > 0 {
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "still open: {:?}",
            pool.stats()
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    // And the pool opens another when asked.
    assert_eq!(pool.fetch_scalar::<i64>(&one()).await.unwrap(), 1);
    pool.close().await;
}

/// A pool closes while statements finish on it.
pub async fn a_pool_closes_under_load(scratch: Scratch) {
    for _ in 0..40 {
        let pool = Pool::connect(&options(&scratch, 2)).await.unwrap();
        let running: Vec<_> = (0..4)
            .map(|_| {
                let pool = pool.clone();
                tokio::spawn(async move { while pool.fetch_all(&one()).await.is_ok() {} })
            })
            .collect();
        tokio::time::sleep(Duration::from_millis(5)).await;
        tokio::time::timeout(Duration::from_secs(10), pool.close())
            .await
            .expect("the pool closes");
        for task in running {
            task.await.unwrap();
        }
        assert!(pool.is_closed());
    }
}

/// A pool may be dropped where no runtime is running, or after its own has
/// ended.
pub async fn a_pool_drops_outside_its_runtime(scratch: Scratch) {
    for min_connections in [0, 1] {
        for runtime_first in [true, false] {
            let options = DbOptions {
                min_connections,
                ..options(&scratch, 2)
            };
            // A thread of its own: the test's runtime is not current there.
            let dropped = std::thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(1)
                    .enable_all()
                    .build()
                    .unwrap();
                let pool = runtime.block_on(async {
                    let pool = Pool::connect(&options).await.unwrap();
                    use_every_connection(&pool).await;
                    pool
                });
                if runtime_first {
                    drop(runtime);
                    drop(pool);
                } else {
                    drop(pool);
                    drop(runtime);
                }
            })
            .join();
            assert!(
                dropped.is_ok(),
                "min_connections {min_connections}, runtime dropped first: {runtime_first}"
            );
        }
    }
}
