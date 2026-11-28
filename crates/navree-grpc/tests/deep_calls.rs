//! Five `#[grpc_service]` blocks in one module, each method reaching the database through
//! the steps an app puts between its handlers and its queries, build at the compiler's
//! default query depth. This file sets no `recursion_limit`: a call's future must not nest
//! so deep that an app needs one, with the `sqlite` feature on as these tests have it.

#[path = "support/mod.rs"]
mod support;

use navree_db::Uow;
use navree_grpc::testing::TestChannel;
use navree_grpc::{GrpcModule, ModuleBuilderGrpcExt, Request, Response, grpc_service};
use navree_http::Result;
use navree_kernel::{Module, ModuleBuilder};
use navree_macros::injectable;
use navree_orm::Model as _;
use navree_testing::{TestApp, TestAppBuilder, principal};
use serde_json::Value;
use uuid::Uuid;

use support::pb::depth::Probe;
use support::pb::depth::accounts_client::AccountsClient;
use support::pb::depth::accounts_server::{Accounts, AccountsServer};
use support::pb::depth::invoices_server::{Invoices, InvoicesServer};
use support::pb::depth::orders_server::{Orders, OrdersServer};
use support::pb::depth::reports_server::{Reports, ReportsServer};
use support::pb::depth::shipments_server::{Shipments, ShipmentsServer};
use support::{Deal, DealsTableModule, insert_deal};

/// Steps of an app's own, each an `async fn` that awaits the next: a handler calls a service,
/// the service a repository, the repository a query.
macro_rules! steps {
    ($($step:ident => $next:ident),* $(,)?) => {$(
        async fn $step(uow: &Uow) -> Result<u64> {
            Ok($next(uow).await? + 1)
        }
    )*};
}

async fn count_deals(uow: &Uow) -> Result<u64> {
    Ok(Deal::query().get(uow).await?.into_models().len() as u64)
}

steps! {
    repository => count_deals,
    service => repository,
    policy => service,
    facade => policy,
    hop_1 => facade,
    hop_2 => hop_1,
    hop_3 => hop_2,
    hop_4 => hop_3,
    hop_5 => hop_4,
    hop_6 => hop_5,
    hop_7 => hop_6,
    hop_8 => hop_7,
}

macro_rules! counting_service {
    ($grpc:ident, $trait:ident, $server:ident) => {
        #[injectable]
        struct $grpc;

        #[grpc_service(server = $server)]
        #[authenticated]
        impl $trait for $grpc {
            async fn count(&self, request: Request<Probe>, uow: Uow) -> Result<Response<Probe>> {
                let counted = hop_8(&uow).await?;
                Ok(Response::new(Probe {
                    count: counted + request.get_ref().count,
                }))
            }
        }
    };
}

counting_service!(AccountsGrpc, Accounts, AccountsServer);
counting_service!(OrdersGrpc, Orders, OrdersServer);
counting_service!(InvoicesGrpc, Invoices, InvoicesServer);
counting_service!(ShipmentsGrpc, Shipments, ShipmentsServer);
counting_service!(ReportsGrpc, Reports, ReportsServer);

struct CountingModule;

impl Module for CountingModule {
    fn register(&self, m: &mut ModuleBuilder) {
        m.grpc_service::<AccountsGrpc>()
            .grpc_service::<OrdersGrpc>()
            .grpc_service::<InvoicesGrpc>()
            .grpc_service::<ShipmentsGrpc>()
            .grpc_service::<ReportsGrpc>();
    }
}

fn counting_app() -> TestAppBuilder {
    TestApp::builder()
        .temp_database()
        .config("http.per_ip_rate_limit", Value::Null)
        .module(navree_db::DatabaseModule::from_config())
        .module(GrpcModule::from_config())
        .module(DealsTableModule)
        .module(CountingModule)
}

/// The file builds at the default depth (it would not otherwise) and the call still runs the
/// method inside its unit of work, one step per level and one deal counted.
#[tokio::test]
async fn a_call_four_steps_from_the_database_runs_at_the_default_depth() {
    let app = counting_app().build().await;
    let user = Uuid::now_v7();
    insert_deal(&app, "Agra renewal", user).await;
    let mut accounts = AccountsClient::new(TestChannel::new(&app).acting_as(principal(user)));
    let reply = accounts
        .count(Probe { count: 100 })
        .await
        .expect("the call runs")
        .into_inner();
    assert_eq!(reply.count, 100 + 1 + 12);
}
