//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::State::Capacity: per-sidecar cap on queued notifications

/// Per-sidecar cap on queued notifications.
pub(crate) const Const: usize = 64;

use std::{
	collections::VecDeque,
	sync::{Mutex, OnceLock},
};

use serde_json::Value;
use Vine::Client;

use crate::dev_log;
