//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionLock::Acquire: `extensionLock:acquire` handler
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: grants the lock for the
//!   extension id to the request id immediately when free, otherwise queues
//!   the request and resolves `null` once `Release` hands the lock over.
//! - `MUST` accept both the plain `[requestId, extensionId]` shape and the
//!   desktop main-process proxy shape `[windowId, requestId, extensionId]`
//!   (VS Code's `ProxyChannel.toService` prepends the window context to the
//!   method arguments) (mechanism: `Request_Triple`).
//! - `Release_Window(<windowId>)`: releases every lock and waiter owned by one
//!   window; the Binary window-close lifecycle calls it so a closed window
//!   cannot keep an extension lock forever.
//! - `MUST NOT` allow two concurrent holders for one extension id (mechanism:
//!   `Table::Held` stores one request id).
//! - `MUST` remove a dropped waiter and release a lock granted but never
//!   observed to the next waiter (mechanism: `Guard` `Drop`).
//! - Refuses a missing or non-string `requestId` or `extensionId` with a
//!   parameter error (mechanism: `Result` via `ok_or_else`).
//!
//! ## Limits
//!
//! - Does not validate that the extension id exists.
//! - Does not persist locks across process restarts.
//!
//! Implementation detail: Guard is a private drop guard used only by Fn.
//! Test harness: the Test module proves exclusive grant and cancellation
//! cleanup; test names stay identities.

use serde_json::{Value, json};
use tokio::sync::oneshot;

use super::Table::{
	DropState, ExtensionState, GrantNext, Map, Release_Window as
	Release_Window_Entries, Waiter,
};

/// Reads `(windowId, requestId, extensionId)` from either
/// `[requestId, extensionId]` or the proxy shape
/// `[windowId, requestId, extensionId]`.
fn Request_Triple(
	Arguments:&[Value],
) -> Option<(Option<String>, &str, &str)> {
	let (WindowID, Request_Index, Extension_Index) = match Arguments.first() {
		// The plain `[requestId, extensionId]` shape. A string first argument
		// followed by a numeric second argument is not the proxy shape (the
		// proxy's second argument is a request-id string), so a string window
		// label such as `"main"` still routes through the proxy arm below.
		Some(Value::String(_))
			if Arguments
				.get(1)
				.is_some_and(|Each| Each.is_number()) =>
		{
			(None, 0, 1)
		},

		Some(First) if Arguments.len() >= 3 => {
			let WindowID = match First {
				Value::String(Text) => Some(Text.clone()),

				Value::Number(Number) => Some(Number.to_string()),

				_ => None,
			};

			(WindowID, 1, 2)
		},

		_ => (None, 0, 1),
	};

	let RequestID = Arguments.get(Request_Index).and_then(Value::as_str)?;

	let ExtensionID = Arguments.get(Extension_Index).and_then(Value::as_str)?;

	Some((WindowID, RequestID, ExtensionID))
}

/// Removes a queued waiter on drop and releases a lock that was granted but
/// never observed.
struct Guard {
	/// Extension id whose table entry the guard cleans up.
	ExtensionID:String,

	/// Request id to remove from the queue or release.
	RequestID:String,

	/// Whether the guard still owns cleanup; cleared once the wait resolves.
	Armed:bool,
}

impl Drop for Guard {
	fn drop(&mut self) {
		if !self.Armed {
			return;
		}

		let mut Table = Map().lock();

		if let Some(State) = Table.get_mut(&self.ExtensionID) {
			State.Waiters.retain(|Each| Each.RequestID != self.RequestID);

			if State.Held.as_deref() == Some(self.RequestID.as_str()) {
				State.Held = None;

				State.HeldWindow = None;

				GrantNext(State);
			}
		}

		DropState(&mut Table, &self.ExtensionID);
	}
}

/// Acquires the extension lock or waits until it is handed over.
///
/// # Errors
///
/// Returns a parameter error when `requestId` or `extensionId` is missing or
/// not a string, or when the waiter's channel is closed.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let (WindowID, RequestID, ExtensionID) = match Request_Triple(&Arguments) {
		Some((WindowID, RequestID, ExtensionID)) => (
			WindowID,
			RequestID.to_string(),
			ExtensionID.to_string(),
		),

		None => {
			return Err(
				"extensionLock:acquire requires requestId and extensionId \
				 strings"
					.to_string(),
			);
		},
	};

	let Receiver = {
		let mut Table = Map().lock();

		let State = Table
			.entry(ExtensionID.clone())
			.or_insert_with(ExtensionState::default);

		if State.Held.is_none() {
			State.Held = Some(RequestID.clone());

			State.HeldWindow = WindowID.clone();

			return Store::Discard::Ack(Store::Discard::Reason::New(
				"ExtensionLock:Acquire",
			));
		}

		let (Sender, Receiver) = oneshot::channel();

		State.Waiters.push_back(Waiter {
			RequestID:RequestID.clone(),
			WindowID:WindowID.clone(),
			Sender,
		});

		Receiver
	};

	let mut Pending = Guard { ExtensionID, RequestID, Armed:true };

	match Receiver.await {
		Ok(()) => {
			Pending.Armed = false;

			Store::Discard::Ack(Store::Discard::Reason::New(
				"ExtensionLock:Acquire",
			))
		},

		Err(_) => {
			Pending.Armed = false;

			Err("extension lock request was cancelled".to_string())
		},
	}
}

/// Releases every lock and waiter owned by one window.
pub fn Release_Window(WindowID:&str) {
	let mut Table = Map().lock();

	Release_Window_Entries(&mut Table, WindowID);
}

#[cfg(test)]
mod Test {
	//! Proves a second acquire waits for release and a dropped waiter releases
	//! its place; no concurrent holder is granted.
	use serde_json::json;

	use super::{super::Release, *};

	/// A second acquire for the same extension waits until the holder releases.
	#[tokio::test]
	async fn second_acquire_waits_for_release() {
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
			Release::Fn(vec![json!("req-a")]).await.is_ok(),
			"release succeeds"
		);

		assert!(
			Second.await.expect("join").is_ok(),
			"second acquire granted after release"
		);

		let _ = Release::Fn(vec![json!("req-b")]).await;
	}

	/// A dropped waiter never holds the lock and does not block a later
	/// request.
	#[tokio::test]
	async fn cancelled_waiter_releases_its_place() {
		use std::future::Future;

		assert!(Fn(vec![json!("req-c"), json!("ext.two")]).await.is_ok());

		let mut Task = Box::pin(Fn(vec![json!("req-d"), json!("ext.two")]));

		// Poll once so the future queues its waiter, then drop it before it
		// can resolve.
		let Waker = futures::task::noop_waker();

		let mut Context = std::task::Context::from_waker(&Waker);

		let _ = Task.as_mut().poll(&mut Context);

		drop(Task);

		assert!(Release::Fn(vec![json!("req-c")]).await.is_ok());

		assert!(
			Fn(vec![json!("req-e"), json!("ext.two")]).await.is_ok(),
			"a fresh request acquires the freed lock"
		);

		let _ = Release::Fn(vec![json!("req-e")]).await;
	}

	/// The desktop workbench's proxy prepends the window id; acquire and
	/// release still pair the request id and extension id correctly.
	#[tokio::test]
	async fn accepts_window_prefixed_arguments() {
		assert!(
			Fn(vec![json!(1), json!("req-window"), json!("ext.window")])
				.await
				.is_ok(),
			"window-prefixed acquire granted at once"
		);

		assert!(
			Release::Fn(vec![json!(1), json!("req-window")])
				.await
				.is_ok(),
			"window-prefixed release succeeds"
		);

		assert!(
			Fn(vec![json!("req-window-2"), json!("ext.window")])
				.await
				.is_ok(),
			"lock freed after window-prefixed release"
		);

		let _ = Release::Fn(vec![json!("req-window-2")]).await;
	}
}
