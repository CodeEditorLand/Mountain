//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::State::State: leaf

use std::{
	collections::{HashMap, VecDeque},
	sync::{Mutex, OnceLock},
};
use serde_json::Value;
use Vine::Client;
use crate::dev_log;

use super::Entry::Struct as Entry;
/// Returns the process-wide per-sidecar queue map.
pub(in crate::Environment::Transport::IPCProvider::Queue) fn Fn() -> &'static Mutex<HashMap<String, Entry>> {
	static Queues:OnceLock<Mutex<HashMap<String, Entry>>> = OnceLock::new();

	Queues.get_or_init(|| Mutex::new(HashMap::new()))
}
