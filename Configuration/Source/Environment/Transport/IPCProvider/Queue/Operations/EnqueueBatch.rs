//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::Operations::EnqueueBatch: leaf

/// Parks an ordered batch of notifications for `SideCarIdentifier` under one
/// admission and makes sure a flusher is waiting for the connection. Returns
/// the queue depth after the push.
pub fn Fn(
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

use std::{
	collections::{HashMap, VecDeque},
	sync::{Mutex, OnceLock},
};
use serde_json::Value;
use Vine::Client;
use crate::dev_log;

use super::super::State::Capacity::Const as Capacity;
use super::super::State::Entry::Struct as Entry;
use super::super::State::State::Fn as State;
use super::super::Drain::Flush::Fn as Flush;
