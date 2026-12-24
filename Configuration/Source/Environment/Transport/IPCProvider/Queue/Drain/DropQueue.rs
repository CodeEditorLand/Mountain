//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::Drain::DropQueue: leaf

use std::{
	collections::{HashMap, VecDeque},
	sync::{Mutex, OnceLock},
};
use serde_json::Value;
use Vine::Client;
use crate::dev_log;

use super::super::State::Entry::Struct as Entry;
use super::super::State::State::Fn as State;
/// Drops every queued notification for the sidecar and clears its entry;
/// returns how many were dropped.
pub(in crate::Environment::Transport::IPCProvider::Queue) fn Fn(SideCarIdentifier:&str) -> usize {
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
