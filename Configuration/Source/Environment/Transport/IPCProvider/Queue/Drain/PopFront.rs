//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::Drain::PopFront: leaf

use std::{
	collections::{HashMap, VecDeque},
	sync::{Mutex, OnceLock},
};
use serde_json::Value;
use Vine::Client;
use crate::dev_log;

use super::super::State::Entry::Struct as Entry;
use super::super::State::State::Fn as State;
/// Pops the next queued notification; clears the flusher flag when the queue
/// runs empty (same lock, so a concurrent `Enqueue` cannot be lost).
pub(in crate::Environment::Transport::IPCProvider::Queue) fn Fn(SideCarIdentifier:&str) -> Option<(String, Value)> {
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
