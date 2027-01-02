//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::State::State: returns the process-wide per-sidecar queue map

/// Returns the process-wide per-sidecar queue map.
pub(crate) fn Fn() -> &'static Mutex<BBTreeMap<String, Entry>> {
	static Queues: OnceLock<Mutex<BBTreeMap<String, Entry>>> = OnceLock::new();

	Queues.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

use std::{
	collections::VecDeque,
	sync::{Mutex, OnceLock},
};

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
use Vine::Client;

use crate::dev_log;
use super::Entry::StateEntryRowType as Entry;
