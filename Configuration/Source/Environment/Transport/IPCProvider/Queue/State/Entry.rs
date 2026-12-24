//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::State::Entry: leaf

use std::{
	collections::{HashMap, VecDeque},
	sync::{Mutex, OnceLock},
};
use serde_json::Value;
use Vine::Client;
use crate::dev_log;
/// Queue plus its single-flusher flag for one sidecar.
#[derive(Default)]
pub(in crate::Environment::Transport::IPCProvider::Queue) struct Struct {
	/// Pending `(method, parameters)` notifications in FIFO order.
	pub(in crate::Environment::Transport::IPCProvider::Queue) Queue:VecDeque<(String, Value)>,

	/// Whether a flusher task is already running for this sidecar.
	pub(in crate::Environment::Transport::IPCProvider::Queue) Flushing:bool,
}
