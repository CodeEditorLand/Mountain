//! # Mountain::Environment::IPCProvider::Queue
//!
//! ## What this is
//!
//! Bounded offline notification queue for `IPCProvider`: when a sidecar is not
//! connected, `Enqueue` parks the `(method, parameters)` pair (oldest dropped
//! past 64 entries per sidecar) and spawns one flusher task per sidecar that
//! awaits `Vine::Client::WaitForClientConnection` (10 s budget) and then sends
//! every queued notification in order through `Vine::Client::SendNotification`.
//!
//! ## Why it exists
//!
//! `SendNotificationToSideCar` used to fail outright whenever Cocoon had not
//! finished its gRPC handshake; workbench notifications emitted during startup
//! were lost. The queue keeps the fire-and-forget contract: the call returns
//! `Ok` once the item is parked, and delivery happens when the connection
//! lands.
//!
//! ## What it refuses
//!
//! - More than 64 queued notifications per sidecar: the oldest is dropped and
//!   the drop is logged.
//! - A sidecar that never connects within 10 s: the queue is dropped and the
//!   drop count is logged, never held forever.

use std::{
	collections::{HashMap, VecDeque},
	sync::{Mutex, OnceLock},
};

use serde_json::Value;
use ::Vine::Client;

use crate::dev_log;

/// Per-sidecar cap on queued notifications.
const Capacity:usize = 64;

/// Budget for the flusher to wait for the sidecar connection.
const WaitBudgetMilliseconds:u64 = 10_000;

/// Queue plus its single-flusher flag for one sidecar.
#[derive(Default)]
struct Entry {
	Queue:VecDeque<(String, Value)>,

	Flushing:bool,
}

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

async fn Flush(SideCarIdentifier:String) {
	let Connected = Client::WaitForClientConnection::Fn(
		&SideCarIdentifier,
		WaitBudgetMilliseconds,
	)
	.await;

	if !Connected {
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
