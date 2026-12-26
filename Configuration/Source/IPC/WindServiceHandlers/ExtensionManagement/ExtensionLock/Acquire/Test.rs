//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Test: extension lock acquire tests

//! Proves a second acquire waits for release and a dropped waiter releases
//! its place; no concurrent holder is granted.

/// A second acquire for the same extension waits until the holder releases.
#[test]
fn second_acquire_waits_for_release() {

	Run(async {
		assert!(
			Fn(vec![json!("req-a"), json!("ext.one")]).await.is_ok(),

			"first acquire granted at once"
		);

		let Second = tokio::spawn(Fn(vec![json!("req-b"), json!("ext.one")]));

		tokio::task::yield_now().await;

		assert!(
			!Second.is_finished(),

			"second acquire waits behind the holder"
		);

		assert!(
			Release::Fn::Fn(vec![json!("req-a")]).await.is_ok(),

			"release succeeds"
		);

		assert!(
			Second.await.expect("join").is_ok(),

			"second acquire granted after release"
		);

		let _ = Release::Fn::Fn(vec![json!("req-b")]).await;
	});
}

/// A dropped waiter never holds the lock and does not block a later
/// request.
#[test]
fn cancelled_waiter_releases_its_place() {

	Run(async {
		assert!(Fn(vec![json!("req-c"), json!("ext.two")]).await.is_ok());

		let mut Task = Box::pin(Fn(vec![json!("req-d"), json!("ext.two")]));

		// Poll once so the future queues its waiter, then drop it before it
		// can resolve.
		let Waker = futures::task::noop_waker();

		let mut Context = std::task::Context::from_waker(&Waker);

		let _ = Task.as_mut().poll(&mut Context);

		drop(Task);

		assert!(Release::Fn::Fn(vec![json!("req-c")]).await.is_ok());

		assert!(
			Fn(vec![json!("req-e"), json!("ext.two")]).await.is_ok(),

			"a fresh request acquires the freed lock"
		);

		let _ = Release::Fn::Fn(vec![json!("req-e")]).await;

		use std::future::Future;
	});
}

/// The desktop workbench's proxy prepends the window id; acquire and
/// release still pair the request id and extension id correctly.
#[test]
fn accepts_window_prefixed_arguments() {

	Run(async {
		assert!(
			Fn(vec![json!(1), json!("req-window"), json!("ext.window")])
				.await
				.is_ok(),

			"window-prefixed acquire granted at once"
		);

		assert!(
			Release::Fn::Fn(vec![json!(1), json!("req-window")]).await.is_ok(),

			"window-prefixed release succeeds"
		);

		assert!(
			Fn(vec![json!("req-window-2"), json!("ext.window")]).await.is_ok(),

			"lock freed after window-prefixed release"
		);

		let _ = Release::Fn::Fn(vec![json!("req-window-2")]).await;
	});
}

/// Runs `Future` on one process-wide multi-thread Tokio runtime shared by
/// every test in this module. Under `ReactorExtensionLock` the lazy global
/// router actor is spawned on the first runtime that uses it, so a per-test
/// runtime would close the router handle when that test ended.
fn Run<F:std::future::Future>(Future:F) -> F::Output {

	static RUNTIME:OnceLock<tokio::runtime::Runtime> = OnceLock::new();

	let Shared = RUNTIME.get_or_init(|| {
		tokio::runtime::Builder::new_multi_thread()
			.worker_threads(2)
			.enable_all()
			.build()
			.expect("build shared ExtensionLock test runtime")
	});

	Shared.block_on(Future)
}

use std::sync::OnceLock;

use serde_json::json;

use super::{super::Release, Dispatch::Fn::Fn};

#[cfg(feature = "ReactorExtensionLock")]
mod Reactor;
