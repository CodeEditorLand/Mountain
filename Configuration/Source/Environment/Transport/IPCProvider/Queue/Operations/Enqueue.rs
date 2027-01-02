//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::Operations::Enqueue: parks a notification for `SideCarIdentifier` and makes sure a flusher is waiting for the connection

/// Parks a notification for `SideCarIdentifier` and makes sure a flusher is
/// waiting for the connection. Returns the queue depth after the push.
pub fn Fn(SideCarIdentifier: &str, Method: String, Parameters: Value) -> usize {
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

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				Flush(SideCarForTask).await;
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");
	}

	Depth
}

use std::{
	collections::VecDeque,
	sync::{Mutex, OnceLock},
};

use serde_json::Value;
use Vine::Client;

use crate::dev_log;
use super::super::{
	Drain::Flush::Fn as Flush,
	State::{
		Capacity::Const as Capacity,
		Entry::StateEntryRowType as Entry,
		State::Fn as State,
	},
};
