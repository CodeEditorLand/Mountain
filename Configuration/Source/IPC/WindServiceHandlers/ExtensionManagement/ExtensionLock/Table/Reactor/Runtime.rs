//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Runtime: lazy router handle and synchronous enqueue path
//!
//! ## Contract
//!
//! - `CurrentRouter` MUST return the process-wide router handle, spawning it on
//!   the current Tokio runtime on first use. It MUST return `Err` instead of
//!   panicking when called outside a Tokio runtime before initialization.
//! - `ActorFor` MUST ask the router for the actor that solely owns one
//!   extension's lock state, creating that actor on first use.
//! - `AllActors` MUST return every extension actor handle; an uninitialized or
//!   closed router has no actors, so release remains a no-op success.
//! - `SendSync` MUST enqueue without awaiting capacity: it first tries the
//!   bounded mailbox; when full it spawns a Tokio task that awaits capacity, or
//!   blocks on the send when no Tokio runtime is current. A closed mailbox is
//!   ignored because its actor (and state) is already gone.
//! - `ReleaseWindowSync` MUST enqueue a window release to every initialized
//!   extension actor through the router without spawning a runtime.
//!
//! ## Limits
//!
//! - The router task lives on the runtime current at first initialization;
//!   dropping that runtime closes the process-wide router handle.
//! - A full-mailbox fallback may be delivered after later commands; cleanup is
//!   idempotent per `(extension, request)`, and dead waiters are skipped by
//!   `LockReactor::GrantNext`, so delayed cleanup cannot grant two holders.

/// Process-wide lazy router handle.
static Router: OnceLock<ReactorHandle<RouterCommand>> = OnceLock::new();

/// Returns the initialized router handle without spawning anything.
fn InitializedRouter() -> Option<&'static ReactorHandle<RouterCommand>> {
	Router.get()
}

/// Returns the process-wide router handle, spawning it on the current Tokio
/// runtime on first use.
fn CurrentRouter() -> Result<&'static ReactorHandle<RouterCommand>, String> {
	if Router.get().is_none() && !Hosted::Execution::Runtime::Available() {
		return Err(
			"extension lock reactor requires a Tokio runtime".to_string()
		);
	}

	Ok(Router.get_or_init(|| {
		let (Handle, _Task) =
			spawn(RouterReactor::default(), RouterCapacity, |_Event: ()| {});

		Handle
	}))
}

/// Returns the reactor that solely owns `Extension`'s lock state, creating it
/// on first use through the router actor.
pub(crate) async fn ActorFor(
	Extension: &str,
) -> Result<ReactorHandle<LockCommand>, String> {
	let RouterHandle = CurrentRouter()?;

	let (Reply, Response) = oneshot::channel();

	RouterHandle
		.send(RouterCommand::Lookup {
			extension: Extension.to_string(),
			reply: Reply,
		})
		.await
		.map_err(|_| {
			"extension lock router is not accepting commands".to_string()
		})?;

	Response.await.map_err(|_| {
		"extension lock router dropped the actor lookup".to_string()
	})
}

/// Returns every extension actor handle; an uninitialized or closed router has
/// no actors, so release remains a no-op success.
pub(crate) async fn AllActors() -> Vec<ReactorHandle<LockCommand>> {
	let Some(RouterHandle) = InitializedRouter() else {
		return Vec::new();
	};

	let (Reply, Response) = oneshot::channel();

	if RouterHandle.send(RouterCommand::Handles { reply: Reply }).await.is_err()
	{
		return Vec::new();
	}

	Response.await.unwrap_or_default()
}

/// Enqueues `Command` without awaiting capacity. When the bounded mailbox is
/// full, a Tokio task (or a blocking fallback outside Tokio) awaits capacity
/// so a dropped guard never loses its cleanup command.
pub(crate) fn SendSync<C: Send + 'static>(
	Handle: &ReactorHandle<C>,

	Command: C,
) {
	match Handle.try_send(Command) {
		Ok(()) => {},

		Err(tokio::sync::mpsc::error::TrySendError::Full(Command)) => {
			let Handle = Handle.clone();

			if Hosted::Execution::Runtime::Available() {
				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						let _ = Handle.send(Command).await;
					},
				);
			} else {
				let _ = futures::executor::block_on(Handle.send(Command));
			}
		},

		Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {},
	}
}

/// Releases every lock and waiter owned by `Window` from the synchronous
/// window-close hook. An uninitialized router means no extension actor exists
/// yet, so there is nothing to release.
pub(crate) fn ReleaseWindowSync(Window: &str) {
	if let Some(RouterHandle) = InitializedRouter() {
		SendSync(
			RouterHandle,
			RouterCommand::ReleaseWindow { window: Window.to_string() },
		);
	}
}

use std::sync::OnceLock;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use tokio::sync::oneshot;

use super::{
	Command::Command as LockCommand,
	Router::{RouterCapacity, RouterCommand, RouterReactor},
};
