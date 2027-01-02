//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::State::WaitBudgetMilliseconds: budget for the flusher to wait for the sidecar connection

/// Budget for the flusher to wait for the sidecar connection.
pub(crate) const Const: u64 = 10_000;

use std::{
	collections::VecDeque,
	sync::{Mutex, OnceLock},
};

use serde_json::Value;
use Vine::Client;

use crate::dev_log;
