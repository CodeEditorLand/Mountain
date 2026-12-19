//! # Mountain::IPC::WindServiceHandlers::ExtensionLock::Acquire
//!
//! ## What this is
//!
//! Wire method `extensionLock:acquire(requestId, extensionId)`: grants the
//! exclusive lock for the extension at once when it is free, otherwise queues
//! the request behind the current holder and resolves once `Release` hands
//! the lock over. A waiting future dropped before it resolves removes its
//! waiter - and, when the lock was already handed to it but never observed,
//! releases it to the next waiter - so a cancelled request cannot hold the
//! lock forever.
//!
//! ## What it refuses
//!
//! - A missing or non-string `requestId` / `extensionId`: parameter error.
//! - A second concurrent holder for one extension id: `Table::Held` names one
//!   request at a time.

use serde_json::{Value, json};
use tokio::sync::oneshot;

use super::Table::{DropState, ExtensionState, GrantNext, Map, Waiter};

/// Removes a queued waiter on drop and releases a lock that was granted but
/// never observed.
struct Guard {
	ExtensionID:String,

	RequestID:String,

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

				GrantNext(State);
			}
		}

		DropState(&mut Table, &self.ExtensionID);
	}
}

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let RequestID = Arguments
		.first()
		.and_then(Value::as_str)
		.ok_or_else(|| {
			"extensionLock:acquire requires a requestId string".to_string()
		})?
		.to_string();

	let ExtensionID = Arguments
		.get(1)
		.and_then(Value::as_str)
		.ok_or_else(|| {
			"extensionLock:acquire requires an extensionId string".to_string()
		})?
		.to_string();

	let Receiver = {
		let mut Table = Map().lock();

		let State = Table
			.entry(ExtensionID.clone())
			.or_insert_with(ExtensionState::default);

		if State.Held.is_none() {
			State.Held = Some(RequestID.clone());

			return Ok(json!(null));
		}

		let (Sender, Receiver) = oneshot::channel();

		State.Waiters.push_back(Waiter { RequestID: RequestID.clone(), Sender });

		Receiver
	};

	let mut Pending = Guard {
		ExtensionID,
		RequestID,
		Armed:true,
	};

	match Receiver.await {
		Ok(()) => {
			Pending.Armed = false;

			Ok(json!(null))
		},

		Err(_) => {
			Pending.Armed = false;

			Err("extension lock request was cancelled".to_string())
		},
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::super::Release;
	use super::*;

	/// A second acquire for the same extension waits until the holder releases.
	#[tokio::test]
	async fn second_acquire_waits_for_release() {
		let First = Fn(vec![json!("req-a"), json!("ext.one")]).await;

		assert!(First.is_ok(), "first acquire granted at once");

		let Second = tokio::spawn(Fn(vec![json!("req-b"), json!("ext.one")]));

		tokio::task::yield_now().await;

		assert!(
			!Second.is_finished(),
			"second acquire waits behind the holder"
		);

		let Released = Release::Fn(vec![json!("req-a")]).await;

		assert!(Released.is_ok(), "release succeeds");

		let Result = Second.await.expect("join");

		assert!(Result.is_ok(), "second acquire granted after release");

		let _ = Release::Fn(vec![json!("req-b")]).await;
	}

	/// A dropped waiter never holds the lock and does not block a later request.
	#[tokio::test]
	async fn cancelled_waiter_releases_its_place() {
		use std::future::Future;

		let First = Fn(vec![json!("req-c"), json!("ext.two")]).await;

		assert!(First.is_ok());

		let Waiting = Fn(vec![json!("req-d"), json!("ext.two")]);

		let mut Task = Box::pin(Waiting);

		// Poll once so the future queues its waiter, then drop it before it
		// can resolve.
		let Waker = futures::task::noop_waker();

		let mut Context = std::task::Context::from_waker(&Waker);

		let _ = Task.as_mut().poll(&mut Context);

		drop(Task);

		let Released = Release::Fn(vec![json!("req-c")]).await;

		assert!(Released.is_ok());

		let Third = Fn(vec![json!("req-e"), json!("ext.two")]).await;

		assert!(Third.is_ok(), "a fresh request acquires the freed lock");

		let _ = Release::Fn(vec![json!("req-e")]).await;
	}
}
