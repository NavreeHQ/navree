//! A SCIM push on a thread with the stack a test thread has by default, 2 MiB, in a debug
//! build, where every future's frames are as large as the sum of its locals. The sink an app
//! writes to map a group to a role does its own work on top of what the request has used by
//! the time the sink is called; a push that leaves it too little overflows the stack of a
//! test, and of a debug server's worker.

use std::sync::atomic::{AtomicUsize, Ordering};

use navree_directory::{
    DirectorySink, GroupChange, ModuleBuilderDirectoryExt, Owner, SinkContext, UserChange,
};
use navree_kernel::{
    BoxError, BoxFuture, Injectable, KernelError, Module, ModuleBuilder, Resolver,
};
use serde_json::{Value, json};

use crate::support::harness;

const USER: &str = "urn:ietf:params:scim:schemas:core:2.0:User";
const GROUP: &str = "urn:ietf:params:scim:schemas:core:2.0:Group";
const PATCH: &str = "urn:ietf:params:scim:api:messages:2.0:PatchOp";

/// A test thread's stack.
const THREAD_STACK: usize = 2 * 1024 * 1024;

/// What a sink that maps a group to a role through a few database calls needs in a debug
/// build, which is what the push must leave it.
const LEFT_FOR_THE_SINK: usize = 1200 * 1024;

/// Where the push's thread began, and the most stack it had used when a sink was called.
static BEGAN: AtomicUsize = AtomicUsize::new(0);
static USED_AT_THE_SINK: AtomicUsize = AtomicUsize::new(0);

fn here() -> usize {
    let marker = 0u8;
    std::ptr::addr_of!(marker) as usize
}

/// A sink that notes how much of the thread's stack the push has used when it is called.
struct StackSink;

impl Injectable for StackSink {
    fn construct(_r: Resolver) -> BoxFuture<'static, Result<Self, KernelError>> {
        Box::pin(async { Ok(StackSink) })
    }
}

impl DirectorySink for StackSink {
    fn upsert_user<'a>(
        &'a self,
        _ctx: &'a SinkContext,
        _change: &'a UserChange,
    ) -> BoxFuture<'a, Result<Option<String>, BoxError>> {
        Box::pin(async { Ok(None) })
    }

    fn deactivate_user<'a>(
        &'a self,
        _ctx: &'a SinkContext,
        _change: &'a UserChange,
    ) -> BoxFuture<'a, Result<(), BoxError>> {
        Box::pin(async { Ok(()) })
    }

    fn upsert_group<'a>(
        &'a self,
        _ctx: &'a SinkContext,
        _change: &'a GroupChange,
    ) -> BoxFuture<'a, Result<Option<String>, BoxError>> {
        let used = BEGAN.load(Ordering::SeqCst).saturating_sub(here());
        USED_AT_THE_SINK.fetch_max(used, Ordering::SeqCst);
        Box::pin(async { Ok(None) })
    }
}

struct StackModule;

impl Module for StackModule {
    fn register(&self, m: &mut ModuleBuilder) {
        m.directory_sink::<StackSink>();
    }
}

fn user(external_id: &str, name: &str) -> Value {
    json!({ "schemas": [USER], "externalId": external_id, "userName": name, "active": true,
        "emails": [{ "primary": true, "type": "work", "value": name }] })
}

/// Adding a member to a group, as an identity provider's push does, runs on a 2 MiB thread and
/// leaves the sink most of it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_group_push_leaves_the_sink_most_of_a_two_mebibyte_stack() {
    let h = harness(|b| {
        b.config("app.url", "https://app.acme.test")
            .module(StackModule)
    })
    .await;
    let created = h.scim(Owner::App).await;
    let token = created.scim_token.unwrap().expose().clone();
    let mut ids = Vec::new();
    for (external_id, name) in [("e-anu", "anu@acme.test"), ("e-gauri", "gauri@acme.test")] {
        let reply = h
            .app
            .client()
            .post("/scim/v2/Users")
            .bearer(&token)
            .header("content-type", "application/scim+json")
            .body(serde_json::to_vec(&user(external_id, name)).unwrap())
            .send()
            .await;
        ids.push(reply.json_value()["id"].as_str().unwrap().to_owned());
    }
    let group = h
        .app
        .client()
        .post("/scim/v2/Groups")
        .bearer(&token)
        .header("content-type", "application/scim+json")
        .body(
            serde_json::to_vec(&json!({
                "schemas": [GROUP], "externalId": "grp-eng", "displayName": "Engineering",
                "members": [{ "value": ids[0] }]
            }))
            .unwrap(),
        )
        .send()
        .await;
    let group_id = group.json_value()["id"].as_str().unwrap().to_owned();
    USED_AT_THE_SINK.store(0, Ordering::SeqCst);

    let second = ids[1].clone();
    std::thread::Builder::new()
        .stack_size(THREAD_STACK)
        .spawn(move || {
            BEGAN.store(here(), Ordering::SeqCst);
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap()
                .block_on(async {
                    h.app
                        .client()
                        .patch(&format!("/scim/v2/Groups/{group_id}"))
                        .bearer(&token)
                        .json(&json!({ "schemas": [PATCH], "Operations": [
                            { "op": "Add", "path": "members", "value": [{ "value": second }] }
                        ] }))
                        .send()
                        .await
                        .assert_status(200);
                });
        })
        .unwrap()
        .join()
        .expect("the push ran to its end on the thread");

    let used = USED_AT_THE_SINK.load(Ordering::SeqCst);
    assert!(used > 0, "the sink was called");
    assert!(
        used + LEFT_FOR_THE_SINK <= THREAD_STACK,
        "the push used {} KiB of {} KiB before it called the sink, leaving {} KiB; it must leave {} KiB",
        used / 1024,
        THREAD_STACK / 1024,
        (THREAD_STACK - used) / 1024,
        LEFT_FOR_THE_SINK / 1024
    );
}
