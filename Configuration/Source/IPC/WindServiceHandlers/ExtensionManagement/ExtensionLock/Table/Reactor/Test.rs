//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Test: reactor lock tests
//!
//! Pure `LockReactor::Apply` tests cover the state machine synchronously;
//! handler tests run on one shared multi-thread runtime so the lazy global
//! router actor stays alive across every test in this binary.

use std::{
	sync::{
		Arc,
		OnceLock,
		atomic::{AtomicUsize, Ordering},
	},
	time::Duration,
};

use serde_json::json;

use tokio::{sync::oneshot, time::timeout};

use super::{
	Command::{Command as LockCommand, Grant},
	LockReactor::LockReactor,
};

use crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::{
	Acquire::{
		Dispatch::Fn::Fn as Acquire,
		Lifecycle::Release_Window::Fn as ReleaseWindow,
	},
	Release::Fn::Fn as Release,
};

/// Runs `Future` on the shared long-lived test runtime.
fn Run<F:std::future::Future>(Future:F) -> F::Output {

	static RUNTIME:OnceLock<tokio::runtime::Runtime> = OnceLock::new();

	let Shared = RUNTIME.get_or_init(|| {
		tokio::runtime::Builder::new_multi_thread()
			.worker_threads(2)
			.enable_all()
			.build()
			.expect("build shared ExtensionLock reactor test runtime")
	});

	Shared.block_on(Future)
}

fn Request(Extension:&str, RequestID:&str) -> Vec<serde_json::Value> {

	vec![json!(RequestID), json!(Extension)]
}

fn AcquireAt(
	Actor:&mut LockReactor,

	RequestID:&str,
) -> oneshot::Receiver<Grant> {

	let (Reply, Response) = oneshot::channel();

	Actor.Apply(LockCommand::Acquire {
		window:Some("actor-window".to_string()),
		request:RequestID.to_string(),
		extension:"ext.reactor.unit".to_string(),
		reply:Reply,
	});

	Response
}

fn AcquireWindowAt(
	Actor:&mut LockReactor,

	WindowID:&str,

	RequestID:&str,
) -> oneshot::Receiver<Grant> {

	let (Reply, Response) = oneshot::channel();

	Actor.Apply(LockCommand::Acquire {
		window:Some(WindowID.to_string()),
		request:RequestID.to_string(),
		extension:"ext.reactor.unit".to_string(),
		reply:Reply,
	});

	Response
}

fn ReleaseAt(Actor:&mut LockReactor, RequestID:&str) {

	let (Reply, mut Done) = oneshot::channel();

	Actor.Apply(LockCommand::Release {
		request:RequestID.to_string(),
		reply:Reply,
	});

	assert!(Done.try_recv().is_ok(), "release acknowledged");
}

/// Free acquire is granted immediately and release makes it free again.
#[test]
fn actor_free_acquire_release_grants_immediately() {

	let mut Actor = LockReactor::New("ext.reactor.unit".to_string());

	let mut First = AcquireAt(&mut Actor, "actor-free-1");

	assert_eq!(First.try_recv().unwrap(), Grant::Granted);

	ReleaseAt(&mut Actor, "actor-free-1");

	let mut Second = AcquireAt(&mut Actor, "actor-free-2");

	assert_eq!(Second.try_recv().unwrap(), Grant::Granted);
}

/// Waiters are granted strictly in arrival order.
#[test]
fn actor_fifo_waiters_granted_in_order() {

	let mut Actor = LockReactor::New("ext.reactor.unit".to_string());

	let _Holder = AcquireAt(&mut Actor, "actor-fifo-holder");

	let mut Second = AcquireAt(&mut Actor, "actor-fifo-second");

	let mut Third = AcquireAt(&mut Actor, "actor-fifo-third");

	assert!(Second.try_recv().is_err(), "second waits");

	assert!(Third.try_recv().is_err(), "third waits");

	ReleaseAt(&mut Actor, "actor-fifo-holder");

	assert_eq!(Second.try_recv().unwrap(), Grant::Granted);

	assert!(Third.try_recv().is_err(), "third still waits behind second");

	ReleaseAt(&mut Actor, "actor-fifo-second");

	assert_eq!(Third.try_recv().unwrap(), Grant::Granted);
}

/// A waiter whose receiver was dropped is skipped and never holds the lock.
#[test]
fn actor_cancelled_waiter_is_skipped() {

	let mut Actor = LockReactor::New("ext.reactor.unit".to_string());

	let _Holder = AcquireAt(&mut Actor, "actor-cancel-holder");

	let Cancelled = AcquireAt(&mut Actor, "actor-cancel-waiter");

	let mut Live = AcquireAt(&mut Actor, "actor-cancel-live");

	drop(Cancelled);

	ReleaseAt(&mut Actor, "actor-cancel-holder");

	assert_eq!(Live.try_recv().unwrap(), Grant::Granted);
}

/// A free acquire whose reply receiver was already dropped must not leak the
/// held lock.
#[test]
fn actor_free_acquire_with_cancelled_reply_does_not_leak() {

	let mut Actor = LockReactor::New("ext.reactor.unit".to_string());

	let (Reply, Response) = oneshot::channel();

	drop(Response);

	Actor.Apply(LockCommand::Acquire {
		window:None,
		request:"actor-cancelled-free".to_string(),
		extension:"ext.reactor.unit".to_string(),
		reply:Reply,
	});

	let mut Next = AcquireAt(&mut Actor, "actor-cancelled-free-next");

	assert_eq!(Next.try_recv().unwrap(), Grant::Granted);
}

/// Guard cleanup removes a queued waiter and releases a held lock, handing it
/// to the next waiter when one is queued.
#[test]
fn actor_cleanup_releases_waiter_and_held_lock() {

	let mut Actor = LockReactor::New("ext.reactor.unit".to_string());

	let _Holder = AcquireAt(&mut Actor, "actor-cleanup-holder");

	let mut Queued = AcquireAt(&mut Actor, "actor-cleanup-queued");

	let mut Dropped = AcquireAt(&mut Actor, "actor-cleanup-dropped");

	Actor.Apply(LockCommand::DropWaiterOrRelease {
		extension:"ext.reactor.unit".to_string(),
		request:"actor-cleanup-dropped".to_string(),
	});

	assert!(
		Dropped.try_recv().is_err(),

		"cleanup dropped the queued waiter's sender"
	);

	Actor.Apply(LockCommand::DropWaiterOrRelease {
		extension:"ext.reactor.unit".to_string(),
		request:"actor-cleanup-holder".to_string(),
	});

	assert_eq!(
		Queued.try_recv().unwrap(),

		Grant::Granted,

		"cleanup of the holder grants the next live waiter"
	);

	ReleaseAt(&mut Actor, "actor-cleanup-queued");

	let mut Fresh = AcquireAt(&mut Actor, "actor-cleanup-fresh");

	assert_eq!(Fresh.try_recv().unwrap(), Grant::Granted);
}

/// Window release drops that window's waiters, releases its held locks and
/// hands them to the next waiter from another window.
#[test]
fn actor_release_window_releases_owned_locks_and_waiters() {

	let mut Actor = LockReactor::New("ext.reactor.unit".to_string());

	let _Held = AcquireWindowAt(&mut Actor, "actor-win-a", "actor-win-held");

	let mut SameWindowWaiter =
		AcquireWindowAt(&mut Actor, "actor-win-a", "actor-win-waiter-same");

	let mut OtherWindowWaiter =
		AcquireWindowAt(&mut Actor, "actor-win-b", "actor-win-waiter-other");

	Actor
		.Apply(LockCommand::ReleaseWindow { window:"actor-win-a".to_string() });

	assert!(
		SameWindowWaiter.try_recv().is_err(),

		"same-window waiter was dropped"
	);

	assert_eq!(
		OtherWindowWaiter.try_recv().unwrap(),

		Grant::Granted,

		"other-window waiter receives the freed lock"
	);

	Actor
		.Apply(LockCommand::ReleaseWindow { window:"actor-win-b".to_string() });

	let mut Fresh =
		AcquireWindowAt(&mut Actor, "actor-win-c", "actor-win-fresh");

	assert_eq!(
		Fresh.try_recv().unwrap(),

		Grant::Granted,

		"other window's held lock was released"
	);
}

/// `SendSync` never loses cleanup when the bounded mailbox is already full;
/// the Tokio spawn fallback delivers it once capacity is available.
#[test]
fn sync_cleanup_reaches_full_mailbox() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("build current-thread runtime");

	Runtime.block_on(async {
		use ::Reactor::Actor::spawn;

		use super::Runtime::SendSync;

		let Extension = "ext.reactor.full";

		let (Actor, Task) =
			spawn(LockReactor::New(Extension.to_string()), 1, |_Event:()| {});

		let (Reply, Response) = oneshot::channel();

		Actor
			.try_send(LockCommand::Acquire {
				window:Some("actor-full-window".to_string()),
				request:"actor-full-held".to_string(),
				extension:Extension.to_string(),
				reply:Reply,
			})
			.expect("fill the capacity-one mailbox");

		// The actor task has not been polled yet on this current-thread
		// runtime, so its mailbox is full and `try_send` cannot enqueue the
		// cleanup directly.
		SendSync(
			&Actor,

			LockCommand::DropWaiterOrRelease {
				extension:Extension.to_string(),
				request:"actor-full-held".to_string(),
			},
		);

		assert_eq!(
			timeout(Duration::from_secs(1), Response)
				.await
				.expect("acquire reply")
				.expect("grant"),

			Grant::Granted
		);

		// The spawned fallback delivers the cleanup, so the lock is free again
		// even though the mailbox was full when the guard dropped.
		let (NextReply, NextResponse) = oneshot::channel();

		Actor
			.send(LockCommand::Acquire {
				window:Some("actor-full-window".to_string()),
				request:"actor-full-next".to_string(),
				extension:Extension.to_string(),
				reply:NextReply,
			})
			.await
			.expect("send next acquire");

		assert_eq!(
			timeout(Duration::from_secs(1), NextResponse)
				.await
				.expect("next acquire reply")
				.expect("grant"),

			Grant::Granted
		);

		drop(Actor);

		Task.await.expect("actor task ends");
	});
}

/// Free acquire and release through the public handlers.
#[test]
fn handlers_free_acquire_and_release() {

	Run(async {
		let Extension = "ext.reactor.free";

		assert!(Acquire(Request(Extension, "free-1")).await.is_ok());

		assert!(Release(vec![json!("free-1")]).await.is_ok());

		assert!(
			timeout(
				Duration::from_secs(1),

				Acquire(Request(Extension, "free-2"))
			)
			.await
			.expect("reacquire within timeout")
			.is_ok(),

			"release frees the lock for the next acquire"
		);

		assert!(Release(vec![json!("free-2")]).await.is_ok());
	});
}

/// The synchronous window-close hook is safe outside a Tokio runtime: an
/// uninitialized router is a no-op, and an initialized router only enqueues.
#[test]
fn sync_release_window_outside_tokio_is_safe() {

	super::Runtime::ReleaseWindowSync("reactor-window-outside-tokio");
}

/// Waiters through the public handlers are granted in FIFO order.
#[test]
fn handlers_fifo_waiters() {

	Run(async {
		let Extension = "ext.reactor.fifo";

		assert!(Acquire(Request(Extension, "fifo-holder")).await.is_ok());

		let Second = tokio::spawn(Acquire(Request(Extension, "fifo-second")));

		tokio::time::sleep(Duration::from_millis(20)).await;

		let Third = tokio::spawn(Acquire(Request(Extension, "fifo-third")));

		tokio::time::sleep(Duration::from_millis(20)).await;

		assert!(!Second.is_finished(), "second waiter is queued");

		assert!(!Third.is_finished(), "third waiter is queued");

		assert!(Release(vec![json!("fifo-holder")]).await.is_ok());

		timeout(Duration::from_secs(1), Second)
			.await
			.expect("second granted")
			.expect("join")
			.expect("acquire ok");

		tokio::time::sleep(Duration::from_millis(20)).await;

		assert!(!Third.is_finished(), "third waits until second releases");

		assert!(Release(vec![json!("fifo-second")]).await.is_ok());

		timeout(Duration::from_secs(1), Third)
			.await
			.expect("third granted")
			.expect("join")
			.expect("acquire ok");

		assert!(Release(vec![json!("fifo-third")]).await.is_ok());
	});
}

/// Aborting a queued acquire drops its guard; the cancelled waiter is skipped
/// and the next live waiter is granted when the holder releases.
#[test]
fn handlers_cancelled_waiter_skipped() {

	Run(async {
		let Extension = "ext.reactor.cancel";

		assert!(Acquire(Request(Extension, "cancel-holder")).await.is_ok());

		let Cancelled =
			tokio::spawn(Acquire(Request(Extension, "cancel-waiter")));

		tokio::time::sleep(Duration::from_millis(20)).await;

		Cancelled.abort();

		assert!(Cancelled.await.is_err(), "cancelled waiter was aborted");

		let Live = tokio::spawn(Acquire(Request(Extension, "cancel-live")));

		tokio::time::sleep(Duration::from_millis(20)).await;

		assert!(!Live.is_finished(), "live waiter is queued");

		assert!(Release(vec![json!("cancel-holder")]).await.is_ok());

		timeout(Duration::from_secs(1), Live)
			.await
			.expect("live waiter granted")
			.expect("join")
			.expect("acquire ok");

		assert!(Release(vec![json!("cancel-live")]).await.is_ok());
	});
}

/// The synchronous window-close hook releases every lock and waiter owned by
/// the closing window across extensions, while other windows keep their place.
#[test]
fn handlers_release_window() {

	Run(async {
		let ExtensionA = "ext.reactor.window.a";

		let ExtensionB = "ext.reactor.window.b";

		let WindowA = "reactor-window-a";

		let WindowB = "reactor-window-b";

		assert!(
			Acquire(vec![
				json!(WindowA),

				json!("window-held-a"),

				json!(ExtensionA)
			])
			.await
			.is_ok()
		);

		assert!(
			Acquire(vec![
				json!(WindowA),

				json!("window-held-b"),

				json!(ExtensionB)
			])
			.await
			.is_ok()
		);

		let SameWindowWaiter = tokio::spawn(Acquire(vec![
			json!(WindowA),

			json!("window-waiter-same"),

			json!(ExtensionA),
		]));

		tokio::time::sleep(Duration::from_millis(20)).await;

		let OtherWindowWaiter = tokio::spawn(Acquire(vec![
			json!(WindowB),

			json!("window-waiter-other"),

			json!(ExtensionA),
		]));

		tokio::time::sleep(Duration::from_millis(20)).await;

		assert!(!SameWindowWaiter.is_finished());

		assert!(!OtherWindowWaiter.is_finished());

		ReleaseWindow(WindowA);

		let SameResult = timeout(Duration::from_secs(1), SameWindowWaiter)
			.await
			.expect("same-window waiter resolves")
			.expect("join");

		assert!(
			SameResult.is_err(),

			"same-window waiter is cancelled by window release"
		);

		let OtherResult = timeout(Duration::from_secs(1), OtherWindowWaiter)
			.await
			.expect("other-window waiter granted")
			.expect("join");

		assert!(
			OtherResult.is_ok(),

			"other-window waiter receives the freed lock"
		);

		// Extension B was also held by WindowA and must be free now.
		assert!(
			timeout(
				Duration::from_secs(1),

				Acquire(Request(ExtensionB, "window-fresh-b"))
			)
			.await
			.expect("extension b reacquire within timeout")
			.is_ok()
		);

		assert!(Release(vec![json!("window-waiter-other")]).await.is_ok());

		assert!(Release(vec![json!("window-fresh-b")]).await.is_ok());
	});
}

/// Concurrent acquire/release tasks on one extension never overlap holders,
/// and every task eventually completes.
#[test]
fn handlers_concurrent_acquire_release() {

	Run(async {
		let Extension = "ext.reactor.concurrent";

		let Active = Arc::new(AtomicUsize::new(0));

		let mut Tasks = Vec::new();

		for Index in 0..24u32 {
			let RequestID = format!("concurrent-{Index}");

			let Extension = Extension.to_string();

			let Active = Arc::clone(&Active);

			Tasks.push(tokio::spawn(async move {
				assert!(Acquire(Request(&Extension, &RequestID)).await.is_ok());

				let Now = Active.fetch_add(1, Ordering::SeqCst) + 1;

				assert_eq!(Now, 1, "exclusive holder for {RequestID}");

				tokio::task::yield_now().await;

				assert_eq!(
					Active.fetch_sub(1, Ordering::SeqCst),

					1,

					"exclusive release for {RequestID}"
				);

				assert!(Release(vec![json!(RequestID)]).await.is_ok());
			}));
		}

		for Task in Tasks {
			timeout(Duration::from_secs(5), Task)
				.await
				.expect("concurrent task within timeout")
				.expect("join");
		}

		assert_eq!(Active.load(Ordering::SeqCst), 0);

		assert!(
			timeout(
				Duration::from_secs(1),

				Acquire(Request(Extension, "concurrent-final"))
			)
			.await
			.expect("final acquire within timeout")
			.is_ok()
		);

		assert!(Release(vec![json!("concurrent-final")]).await.is_ok());
	});
}
