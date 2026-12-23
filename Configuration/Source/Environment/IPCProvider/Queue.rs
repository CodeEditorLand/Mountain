//! # LibraryMountain::Environment::IPCProvider::Queue: offline notification queue
//!
//! ## Contract
//!
//! - `Enqueue(<SideCarIdentifier>, <Method>, <Parameters>) -> usize`: parks the
//!   `(Method, Parameters)` pair for a sidecar, dropping the oldest entry past
//!   64 per sidecar, and starts one flusher task per sidecar.
//! - `EnqueueBatch(<SideCarIdentifier>, <Notifications>) -> usize`: parks an
//!   ordered batch under one admission, dropping the oldest entries past 64 per
//!   sidecar, and starts one flusher task per sidecar.
//! - `MUST` await `Vine::Client::WaitForClientConnection` with a 10 s budget
//!   and then send every queued notification in order via
//!   `Vine::Client::SendNotification`.
//! - Refuses queues over 64 entries per sidecar (mechanism: `if` + `pop_front`,
//!   drop logged) and a sidecar that does not connect within 10 s (mechanism:
//!   `DropQueue`, drop count logged).
//!
//! ## Limits
//!
//! - `Enqueue` returns `0` when the queue mutex is poisoned.
//! - A failed flush send is logged and the item is not retried.
//!
//! Because: startup notifications would otherwise be lost before Cocoon's
//! handshake completes.
//!
//! Cohesive mechanism: Enqueue, PopFront, DropQueue and Flush share the
//! process-wide queue map and its single-flusher invariant.

use std::{
	collections::{HashMap, VecDeque},
	sync::{Mutex, OnceLock},
};

use serde_json::Value;
use Vine::Client;

use crate::dev_log;

/// Per-sidecar cap on queued notifications.
const Capacity:usize = 64;

/// Budget for the flusher to wait for the sidecar connection.
const WaitBudgetMilliseconds:u64 = 10_000;

/// Queue plus its single-flusher flag for one sidecar.
#[derive(Default)]
struct Entry {
	/// Pending `(method, parameters)` notifications in FIFO order.
	Queue:VecDeque<(String, Value)>,

	/// Whether a flusher task is already running for this sidecar.
	Flushing:bool,
}

/// Returns the process-wide per-sidecar queue map.
fn State() -> &'static Mutex<HashMap<String, Entry>> {
	static Queues:OnceLock<Mutex<HashMap<String, Entry>>> = OnceLock::new();

	Queues.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Parks a notification for `SideCarIdentifier` and makes sure a flusher is
/// waiting for the connection. Returns the queue depth after the push.
pub fn Enqueue(
	SideCarIdentifier:&str,

	Method:String,

	Parameters:Value,
) -> usize {
	let (Depth, ShouldFlush) = match State().lock() {
		Ok(mut Guard) => {
			let Entry = Guard.entry(SideCarIdentifier.to_string()).or_default();

			if Entry.Queue.len() >= Capacity {
				let _ = Entry.Queue.pop_front();

				dev_log!(
					"ipc",
					"warn: offline queue for '{}' is full ({}); dropped \
					 oldest notification",
					SideCarIdentifier,
					Capacity
				);
			}

			Entry.Queue.push_back((Method, Parameters));

			let ShouldFlush = !Entry.Flushing;

			Entry.Flushing = true;

			(Entry.Queue.len(), ShouldFlush)
		},

		Err(_) => {
			return 0;
		},
	};

	if ShouldFlush {
		let SideCarForTask = SideCarIdentifier.to_string();

		tokio::spawn(async move {
			Flush(SideCarForTask).await;
		});
	}

	Depth
}

/// Parks an ordered batch of notifications for `SideCarIdentifier` under one
/// admission and makes sure a flusher is waiting for the connection. Returns
/// the queue depth after the push.
pub fn EnqueueBatch(
	SideCarIdentifier:&str,

	Notifications:Vec<(String, Value)>,
) -> usize {
	let (Depth, ShouldFlush) = match State().lock() {
		Ok(mut Guard) => {
			let Entry = Guard.entry(SideCarIdentifier.to_string()).or_default();

			for (Method, Parameters) in Notifications {
				if Entry.Queue.len() >= Capacity {
					let _ = Entry.Queue.pop_front();

					dev_log!(
						"ipc",
						"warn: offline queue for '{}' is full ({}); dropped \
						 oldest notification",
						SideCarIdentifier,
						Capacity
					);
				}

				Entry.Queue.push_back((Method, Parameters));
			}

			let ShouldFlush = !Entry.Flushing;

			Entry.Flushing = true;

			(Entry.Queue.len(), ShouldFlush)
		},

		Err(_) => {
			return 0;
		},
	};

	if ShouldFlush {
		let SideCarForTask = SideCarIdentifier.to_string();

		tokio::spawn(async move {
			Flush(SideCarForTask).await;
		});
	}

	Depth
}

/// Pops the next queued notification; clears the flusher flag when the queue
/// runs empty (same lock, so a concurrent `Enqueue` cannot be lost).
fn PopFront(SideCarIdentifier:&str) -> Option<(String, Value)> {
	let mut Guard = match State().lock() {
		Ok(Guard) => Guard,

		Err(_) => {
			return None;
		},
	};

	let Entry = Guard.get_mut(SideCarIdentifier)?;

	match Entry.Queue.pop_front() {
		Some(Item) => Some(Item),

		None => {
			Entry.Flushing = false;

			None
		},
	}
}

/// Drops every queued notification for the sidecar and clears its entry;
/// returns how many were dropped.
fn DropQueue(SideCarIdentifier:&str) -> usize {
	let mut Guard = match State().lock() {
		Ok(Guard) => Guard,

		Err(_) => {
			return 0;
		},
	};

	match Guard.remove(SideCarIdentifier) {
		Some(Entry) => Entry.Queue.len(),

		None => 0,
	}
}

/// Waits for the sidecar connection, then drains the queue in order.
async fn Flush(SideCarIdentifier:String) {
	if !Client::WaitForClientConnection::Fn(
		&SideCarIdentifier,
		WaitBudgetMilliseconds,
	)
	.await
	{
		let Dropped = DropQueue(&SideCarIdentifier);

		if Dropped > 0 {
			dev_log!(
				"ipc",
				"warn: sidecar '{}' did not connect within {} ms; dropped {} \
				 queued notification(s)",
				SideCarIdentifier,
				WaitBudgetMilliseconds,
				Dropped
			);
		}

		return;
	}

	loop {
		match PopFront(&SideCarIdentifier) {
			None => {
				break;
			},

			Some((Method, Parameters)) => {
				match Client::SendNotification::Fn(
					SideCarIdentifier.clone(),
					Method.clone(),
					Parameters,
				)
				.await
				{
					Ok(()) => {},

					Err(Error) => {
						dev_log!(
							"ipc",
							"warn: queued notification '{}' to '{}' failed: {}",
							Method,
							SideCarIdentifier,
							Error
						);
					},
				}
			},
		}
	}
}
