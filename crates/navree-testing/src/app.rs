//! [`TestApp`] and [`TestAppBuilder`].

use std::any::Any;
use std::sync::Arc;

use http::HeaderValue;
use navree_config::{ConfigModule, ConfigSources, ModuleBuilderConfigExt};
use navree_contracts::Principal;
use navree_http::{HttpModule, HttpServer, build_router};
use navree_kernel::__private::PassedModule;
use navree_kernel::{App, AppBuilder, AppContext, BoxError, Module, ModuleBuilder};

use crate::auth::TestAuthenticator;
use crate::client::Target;
use crate::{TempDirGuard, TestClient, temp_sqlite_url};

/// A booted app under test.
///
/// Build one with [`TestApp::builder`] (modules, configuration, a temporary
/// database, overrides) or boot an app root built elsewhere with
/// [`TestApp::from_builder`]. Then send requests with [`client`](TestApp::client)
/// or [`acting_as`](TestApp::acting_as), resolve providers with
/// [`get`](TestApp::get) and run commands with
/// [`run_command`](TestApp::run_command).
///
/// When the app registers no `dyn Authenticator`, a
/// [`TestAuthenticator`] is installed, so routes that need a signed-in user
/// boot and answer 401 to guests and 200 to [`acting_as`](TestApp::acting_as)
/// clients.
///
/// Dropping the app cancels its shutdown token and deletes its temporary
/// directories; [`shutdown`](TestApp::shutdown) also runs the shutdown hooks.
pub struct TestApp {
    app: App,
    /// What its clients share; `None` without `HttpModule`.
    target: Option<Arc<Target>>,
    /// Temporary directories (databases) removed with the app; declared
    /// after it so they are dropped after it.
    temp: Vec<TempDirGuard>,
    /// What [`TestAppBuilder::hold`] keeps alive; dropped last.
    held: Vec<Box<dyn Any + Send + Sync>>,
}

impl TestApp {
    /// Starts building a test app.
    pub fn builder() -> TestAppBuilder {
        TestAppBuilder::default()
    }

    /// Boots an app whose root the caller built (with its own
    /// `ConfigModule`; use [`temp_sqlite_url`] for its database). Nothing
    /// is added except a [`TestAuthenticator`] when the app has no
    /// authenticator.
    ///
    /// ```no_run
    /// # async fn demo() {
    /// use navree_config::{ConfigModule, ConfigSources};
    /// use navree_http::HttpModule;
    /// use navree_kernel::Navree;
    /// use navree_testing::{TestApp, temp_sqlite_url};
    ///
    /// let (url, _db) = temp_sqlite_url();
    /// let sources = ConfigSources::new().set("database.url", url);
    /// let app = TestApp::from_builder(
    ///     Navree::app()
    ///         .module(ConfigModule::for_root(sources))
    ///         .module(HttpModule),
    /// )
    /// .await;
    /// # }
    /// ```
    ///
    /// # Panics
    ///
    /// When the app fails to boot.
    pub async fn from_builder(builder: AppBuilder) -> TestApp {
        Self::boot(builder)
            .await
            .unwrap_or_else(|error| panic!("the test app failed to boot:\n{error}"))
    }

    async fn boot(builder: AppBuilder) -> Result<TestApp, BoxError> {
        let builder = if TestAuthenticator::is_missing(&builder) {
            TestAuthenticator::install(builder)
        } else {
            builder
        };
        let app = builder.boot().await?;
        let ctx = app.ctx();
        let target = match ctx.try_get::<HttpServer>().await {
            Some(server) => Some(Arc::new(Target {
                router: build_router(ctx).await?,
                origin: server
                    .options()
                    .cors
                    .allowed_origins
                    .first()
                    .and_then(|origin| HeaderValue::from_str(origin.trim()).ok()),
                test_auth: TestAuthenticator::is_active(ctx).await,
            })),
            None => None,
        };
        Ok(TestApp {
            app,
            target,
            temp: Vec::new(),
            held: Vec::new(),
        })
    }

    /// Resolves the provider of `T` (ignoring visibility, like
    /// [`AppContext::get`]).
    ///
    /// # Panics
    ///
    /// When `T` cannot be resolved.
    pub async fn get<T: ?Sized + Send + Sync + 'static>(&self) -> Arc<T> {
        self.ctx().get::<T>().await.unwrap_or_else(|error| {
            panic!(
                "TestApp::get::<{}>() failed: {error}",
                std::any::type_name::<T>()
            )
        })
    }

    /// Runs the registered command `name` with `args` against this app (as
    /// `navree <name> <args...>` would, without booting a second app).
    pub async fn run_command(&self, name: &str, args: &[&str]) -> Result<(), BoxError> {
        let args = args.iter().map(|arg| (*arg).to_owned()).collect();
        self.app.run_command(name, args).await
    }

    /// Shuts the app down gracefully (cancels the shutdown token, waits for
    /// tracked tasks, runs the `on_shutdown` hooks), then deletes its
    /// temporary directories. Dropping a `TestApp` only cancels the token.
    pub async fn shutdown(self) -> Result<(), BoxError> {
        let TestApp {
            app,
            target,
            temp,
            held,
        } = self;
        drop(target);
        let result = app.shutdown().await;
        drop(temp);
        drop(held);
        result
    }

    /// The app context.
    pub fn ctx(&self) -> &AppContext {
        self.app.ctx()
    }

    /// A new client with an empty cookie jar.
    ///
    /// # Panics
    ///
    /// When the app has no `HttpModule`.
    pub fn client(&self) -> TestClient {
        let target = self
            .target
            .clone()
            .expect("TestApp::client needs HttpModule in the app");
        TestClient::new(target)
    }

    /// A new client (empty cookie jar) whose requests are authenticated as
    /// `principal`; see [`TestClient::acting_as`].
    ///
    /// # Panics
    ///
    /// When the app has no `HttpModule`, or authenticates with an
    /// authenticator of its own (see [`TestAppBuilder::fake_auth`]).
    pub fn acting_as(&self, principal: Principal) -> TestClient {
        self.client().acting_as(principal)
    }
}

impl std::fmt::Debug for TestApp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TestApp")
            .field("app", &self.app)
            .field("http", &self.target.is_some())
            .finish()
    }
}

/// Builds a [`TestApp`]: the root modules are
/// `ConfigModule::for_root(sources)` (no sources unless
/// [`sources`](TestAppBuilder::sources) says otherwise, plus every
/// [`config`](TestAppBuilder::config) value), `HttpModule` (a configured
/// `HttpModule::for_root(..)` added with [`module`](TestAppBuilder::module)
/// takes its place) and the added modules, in order. Do not add a
/// `ConfigModule` yourself: it would be configured twice.
///
/// Logbook is off in test apps (`logbook.enabled = false` under the
/// default sources); turn it back on with
/// `.config("logbook.enabled", true)`, usually with
/// `.config("logbook.store", "memory")`.
#[derive(Default)]
pub struct TestAppBuilder {
    app: AppBuilder,
    /// The added modules, each with the type it was added as, which the kernel's plugin
    /// checks read.
    modules: Vec<PassedModule>,
    sources: ConfigSources,
    /// Whether [`sources`](TestAppBuilder::sources) replaced the defaults.
    custom_sources: bool,
    /// `config` values, set over `sources` at build time.
    config: Vec<(String, serde_json::Value)>,
    fake_auth: bool,
    temp: Vec<TempDirGuard>,
    held: Vec<Box<dyn Any + Send + Sync>>,
}

impl TestAppBuilder {
    /// Keeps `value` alive as long as the app, and drops it after the app
    /// (and its temporary directories): a guard that drops a test's own
    /// database on a server, say.
    pub fn hold(mut self, value: impl Any + Send + Sync) -> Self {
        self.held.push(Box::new(value));
        self
    }

    /// Replaces the base configuration sources. The default is none at all,
    /// so tests never read `.env`, `config/app.toml` or the process
    /// environment; [`config`](TestAppBuilder::config) values still go on top.
    pub fn sources(mut self, sources: ConfigSources) -> Self {
        self.sources = sources;
        self.custom_sources = true;
        self
    }

    /// Points `database.url` at a SQLite file in a fresh temporary
    /// directory (deleted with the app) and sets
    /// `database.migrate_on_boot = true`, so every app gets its own,
    /// migrated database.
    ///
    /// The database is SQLite, which navree-db compiles only with its
    /// `sqlite` feature (the facade's `sqlite`): a crate whose tests use
    /// this turns the feature on in its `[dev-dependencies]`, and without
    /// it the app stops at boot asking for the feature.
    pub fn temp_database(mut self) -> Self {
        let (url, guard) = temp_sqlite_url();
        self.temp.push(guard);
        self.config("database.url", url)
            .config("database.migrate_on_boot", true)
    }

    /// Points `database.url` at an in-memory SQLite database, migrated on
    /// boot: the fastest database for tests, gone with the app. Its pool
    /// keeps exactly one connection (every connection would open a
    /// database of its own), so a unit of work holds the database until it
    /// ends. Needs navree-db's `sqlite` feature, like
    /// [`temp_database`](TestAppBuilder::temp_database).
    pub fn memory_database(self) -> Self {
        self.config("database.url", "sqlite::memory:")
            .config("database.max_connections", 1)
            .config("database.min_connections", 1)
            .config("database.migrate_on_boot", true)
    }

    /// Replaces the unnamed provider of `T` with `value` wherever it is
    /// registered (or registers it globally); see `AppBuilder::override_value`.
    pub fn override_value<T: ?Sized + Send + Sync + 'static>(mut self, value: Arc<T>) -> Self {
        self.app = self.app.override_value(value);
        self
    }

    /// Sets configuration key `key` (a dotted path) to `value`, above every
    /// other source ([`ConfigSources::set`]); later calls win.
    pub fn config(mut self, key: &str, value: impl Into<serde_json::Value>) -> Self {
        self.config.push((key.to_owned(), value.into()));
        self
    }

    /// Adds a root module.
    pub fn module(mut self, m: impl Module) -> Self {
        self.modules.push(PassedModule::of(m));
        self
    }

    /// Authenticates with the [`TestAuthenticator`] even if a module
    /// registers its own `dyn Authenticator`, so
    /// [`TestApp::acting_as`] works (and the app's own authentication does not).
    pub fn fake_auth(mut self) -> Self {
        self.fake_auth = true;
        self
    }

    /// Boots the app.
    ///
    /// # Panics
    ///
    /// When the app fails to boot.
    pub async fn build(self) -> TestApp {
        self.try_build()
            .await
            .unwrap_or_else(|error| panic!("the test app failed to boot:\n{error}"))
    }

    /// Boots the app, returning the boot error instead of panicking.
    pub async fn try_build(self) -> Result<TestApp, BoxError> {
        let sets = |section: &str| {
            self.sources.sets(section)
                || self.config.iter().any(|(key, _)| {
                    key.strip_prefix(section)
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
                })
        };
        let harness = HarnessSettings {
            logbook: !self.custom_sources && !sets("logbook"),
            hashing: !sets("hashing"),
        };
        let base = if self.custom_sources {
            self.sources
        } else {
            // Logbook records nothing in tests unless a test turns it on.
            self.sources.set("logbook.enabled", false)
        };
        // Password hashing is cheap in a test app, so tests that sign people in need no setting and
        // run in parallel without each holding the production memory cost: Argon2's smallest
        // memory, one pass and one lane. A test that sets any `hashing.*` itself, as a config
        // value or in its sources, keeps exactly what it set. Only the test harness does this.
        let base = if harness.hashing {
            base.set("hashing.memory_kib", CHEAP_HASHING_MEMORY_KIB)
                .set("hashing.iterations", 1)
                .set("hashing.parallelism", 1)
        } else {
            base
        };
        let sources = self
            .config
            .into_iter()
            .fold(base, |sources, (key, value)| sources.set(&key, value));
        let mut builder = self
            .app
            .module(ConfigModule::for_root(sources))
            .module(harness)
            .module(HttpModule);
        for module in self.modules {
            builder = builder.passed_module(module);
        }
        if self.fake_auth {
            builder = TestAuthenticator::install(builder);
        }
        let mut app = TestApp::boot(builder).await?;
        app.temp = self.temp;
        app.held = self.held;
        Ok(app)
    }
}

/// Claims the sections the harness itself set and the test did not, so an app whose modules do
/// not read them is not told that it set something nothing reads (which stops the boot under
/// `app.strict_config`). A section the test sets is not claimed: a misspelled one is reported.
#[derive(Clone, Copy)]
struct HarnessSettings {
    logbook: bool,
    hashing: bool,
}

impl Module for HarnessSettings {
    fn register(&self, m: &mut ModuleBuilder) {
        if self.logbook {
            m.config_claim("logbook");
        }
        if self.hashing {
            m.config_claim("hashing");
        }
    }
}

/// Argon2's smallest memory cost, in KiB (`8 * parallelism`).
const CHEAP_HASHING_MEMORY_KIB: u32 = 8;

impl std::fmt::Debug for TestAppBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TestAppBuilder")
            .field(
                "modules",
                &self.modules.iter().map(|m| m.name()).collect::<Vec<_>>(),
            )
            .field("sources", &self.sources)
            .field("custom_sources", &self.custom_sources)
            .field(
                "config",
                &self.config.iter().map(|(key, _)| key).collect::<Vec<_>>(),
            )
            .field("fake_auth", &self.fake_auth)
            .field("temp", &self.temp)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::TestApp;

    /// The notices plugin: its crate is this module.
    mod navree_plugin_notices {
        use navree_kernel::{Module, ModuleBuilder, ModuleId, PluginInfo};

        /// The plugin's info.
        const NOTICES: PluginInfo =
            PluginInfo::new("navree-plugin-notices", module_path!(), "notices", "1.0.0");

        /// The plugin's module.
        pub struct NoticesModule;

        impl Module for NoticesModule {
            fn register(&self, m: &mut ModuleBuilder) {
                m.plugin(NOTICES);
            }
        }

        /// A module of the plugin's crate that names no plugin, and whose id names a type
        /// of another crate.
        pub struct Helper;

        impl Module for Helper {
            fn id(&self) -> ModuleId {
                ModuleId::named::<String>("Helper")
            }

            fn register(&self, _: &mut ModuleBuilder) {}
        }
    }

    #[tokio::test]
    async fn a_module_added_to_the_test_app_keeps_the_type_it_was_added_as() {
        use navree_plugin_notices::{Helper, NoticesModule};

        // By its id `Helper` is in no plugin's crate: only its own type, which the test app
        // hands on to the kernel, puts it in the notices plugin's crate.
        let app = TestApp::builder()
            .module(NoticesModule)
            .module(Helper)
            .build()
            .await;
        let report = app.ctx().plugins();
        let notices = &report.plugins[0];
        let modules: Vec<&str> = notices
            .modules
            .iter()
            .map(|module| module.id.name())
            .collect();
        assert!(modules.contains(&"Helper"), "{modules:?}");
        app.shutdown().await.unwrap();
    }
}
