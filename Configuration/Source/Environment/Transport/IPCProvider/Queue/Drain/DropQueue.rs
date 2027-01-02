//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::Drain::DropQueue: drops every queued notification for the sidecar and clears its entry; returns how many were dropped

/// Drops every queued notification for the sidecar and clears its entry;
/// returns how many were dropped.
pub(crate) fn Fn(SideCarIdentifier: &str) -> usize {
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

use std::{
	collections::VecDeque,
	sync::{Mutex, OnceLock},
};

use serde_json::Value;
use Vine::Client;

use crate::dev_log;
use super::super::State::{
	Entry::StateEntryRowType as Entry,
	State::Fn as State,
};
