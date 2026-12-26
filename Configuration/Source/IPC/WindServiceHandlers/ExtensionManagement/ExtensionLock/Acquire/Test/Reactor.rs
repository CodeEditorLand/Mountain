//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Test::Reactor: drop-guard tests for `ReactorExtensionLock`

use std::time::Duration;

use serde_json::json;

use tokio::{sync::oneshot, time::timeout};

use super::Run;

use crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::{
	Acquire::{Contract::Guard::Struct as Guard, Dispatch::Fn::Fn as Acquire},
	Release::Fn::Fn as Release,
	Table::Reactor::{Command::Command as LockCommand, Runtime::ActorFor},
};

fn Request(Extension:&str, RequestID:&str) -> Vec<serde_json::Value> {

	vec![json!(RequestID), json!(Extension)]
}

/// Dropping an armed guard for the current holder releases the held lock and
/// lets the next request acquire it.
#[test]
fn guard_drop_releases_held_lock() {

	Run(async {
		let Extension = "ext.reactor.guard.held";

		assert!(Acquire(Request(Extension, "guard-held-owner")).await.is_ok());

		let Actor = ActorFor(Extension).await.expect("actor handle");

		// Model an acquire future cancelled after the actor granted the lock
		// but before the handler observed the grant: the armed guard still
		// owns cleanup.
		let Pending = Guard {
			ExtensionID:Extension.to_string(),
			RequestID:"guard-held-owner".to_string(),
			Actor,
			Armed:true,
		};

		drop(Pending);

		assert!(
			timeout(
				Duration::from_secs(1),

				Acquire(Request(Extension, "guard-held-next"))
			)
			.await
			.expect("next acquire after guard drop")
			.is_ok()
		);

		assert!(Release(vec![json!("guard-held-next")]).await.is_ok());
	});
}

/// Dropping an armed guard for a queued request removes its waiter, so the
/// queued acquire resolves cancelled and never holds the lock.
#[test]
fn guard_drop_releases_queued_waiter() {

	Run(async {
		let Extension = "ext.reactor.guard.waiter";

		assert!(
			Acquire(Request(Extension, "guard-waiter-holder")).await.is_ok()
		);

		let Actor = ActorFor(Extension).await.expect("actor handle");

		let (Reply, Response) = oneshot::channel();

		Actor
			.send(LockCommand::Acquire {
				window:Some("guard-waiter-window".to_string()),
				request:"guard-waiter-queued".to_string(),
				extension:Extension.to_string(),
				reply:Reply,
			})
			.await
			.expect("enqueue waiter");

		// Barrier: the actor handles commands FIFO, so this reply proves the
		// waiter command above has been applied.
		let (BarrierReply, Barrier) = oneshot::channel();

		Actor
			.send(LockCommand::Release {
				request:"guard-waiter-nonexistent".to_string(),
				reply:BarrierReply,
			})
			.await
			.expect("enqueue barrier");

		Barrier.await.expect("barrier reply");

		let Pending = Guard {
			ExtensionID:Extension.to_string(),
			RequestID:"guard-waiter-queued".to_string(),
			Actor,
			Armed:true,
		};

		drop(Pending);

		// Cleanup drops the queued waiter's reply sender, cancelling it.
		assert!(
			timeout(Duration::from_secs(1), Response)
				.await
				.expect("waiter resolves after guard cleanup")
				.is_err(),

			"guard cleanup dropped the queued waiter"
		);

		assert!(Release(vec![json!("guard-waiter-holder")]).await.is_ok());

		assert!(
			timeout(
				Duration::from_secs(1),

				Acquire(Request(Extension, "guard-waiter-fresh"))
			)
			.await
			.expect("fresh acquire after holder release")
			.is_ok()
		);

		assert!(Release(vec![json!("guard-waiter-fresh")]).await.is_ok());
	});
}

/// A disarmed guard (one whose acquire resolved) must not release the lock.
#[test]
fn disarmed_guard_drop_leaves_held_lock() {

	Run(async {
		let Extension = "ext.reactor.guard.disarmed";

		assert!(
			Acquire(Request(Extension, "guard-disarmed-holder")).await.is_ok()
		);

		let Actor = ActorFor(Extension).await.expect("actor handle");

		drop(Guard {
			ExtensionID:Extension.to_string(),
			RequestID:"guard-disarmed-holder".to_string(),
			Actor,
			Armed:false,
		});

		let Waiter =
			tokio::spawn(Acquire(Request(Extension, "guard-disarmed-waiter")));

		tokio::time::sleep(Duration::from_millis(20)).await;

		assert!(
			!Waiter.is_finished(),

			"disarmed guard must not release the held lock"
		);

		assert!(Release(vec![json!("guard-disarmed-holder")]).await.is_ok());

		timeout(Duration::from_secs(1), Waiter)
			.await
			.expect("waiter granted after release")
			.expect("join")
			.expect("acquire ok");

		assert!(Release(vec![json!("guard-disarmed-waiter")]).await.is_ok());
	});
}
