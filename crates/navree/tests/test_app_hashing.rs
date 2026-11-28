//! A `TestApp` hashes passwords cheaply unless the test sets `hashing.*` itself.

use navree::crypto::{CryptoModule, Hasher, generate_key};
use navree::testing::TestApp;

async fn hash_of(app: TestApp) -> String {
    let hasher = app.get::<Hasher>().await;
    hasher.hash("correct horse battery").await.expect("a hash")
}

/// With no `hashing.*` set, the cost is Argon2's smallest: 8 KiB, one pass, one lane.
#[tokio::test]
async fn a_test_app_hashes_cheaply() {
    let app = TestApp::builder()
        .config("app.key", generate_key())
        .module(CryptoModule)
        .build()
        .await;
    let hash = hash_of(app).await;
    assert!(hash.contains("m=8,t=1,p=1"), "{hash}");
}

/// A test that sets a `hashing.*` key keeps what it set, and the others stay the framework's.
#[tokio::test]
async fn a_setting_of_the_test_wins() {
    let app = TestApp::builder()
        .config("app.key", generate_key())
        .config("hashing.memory_kib", 1024)
        .module(CryptoModule)
        .build()
        .await;
    let hash = hash_of(app).await;
    assert!(hash.contains("m=1024,t=2,p=1"), "{hash}");
}

/// Sources the test gives are read the same way: a `set` of its own wins.
#[tokio::test]
async fn a_setting_in_the_tests_sources_wins() {
    let sources = navree::config::ConfigSources::new()
        .set("app.key", generate_key())
        .set("hashing.iterations", 3);
    let app = TestApp::builder()
        .sources(sources)
        .module(CryptoModule)
        .build()
        .await;
    let hash = hash_of(app).await;
    assert!(hash.contains("t=3"), "{hash}");
}
