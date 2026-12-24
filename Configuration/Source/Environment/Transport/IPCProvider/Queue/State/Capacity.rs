//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::State::Capacity: leaf

use std::{
	collections::{HashMap, VecDeque},
	sync::{Mutex, OnceLock},
};
use serde_json::Value;
use Vine::Client;
use crate::dev_log;
/// Per-sidecar cap on queued notifications.
pub(in crate::Environment::Transport::IPCProvider::Queue) const Const:usize = 64;
