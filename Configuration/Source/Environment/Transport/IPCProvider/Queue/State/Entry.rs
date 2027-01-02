//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::State::Entry: queue plus its single-flusher flag for one sidecar

/// Queue plus its single-flusher flag for one sidecar.
#[derive(Default)]
pub(crate) struct StateEntryRowType {
	/// Pending `(method, parameters)` notifications in FIFO order.
	pub(crate) Queue: VecDeque<(String, Value)>,

	/// Whether a flusher task is already running for this sidecar.
	pub(crate) Flushing: bool,
}

use std::{
	collections::VecDeque,
	sync::{Mutex, OnceLock},
};

use serde_json::Value;
use Vine::Client;

use crate::dev_log;
