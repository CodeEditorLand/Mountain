//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::State::WaitBudgetMilliseconds: leaf

use std::{
	collections::{HashMap, VecDeque},
	sync::{Mutex, OnceLock},
};
use serde_json::Value;
use Vine::Client;
use crate::dev_log;
/// Budget for the flusher to wait for the sidecar connection.
pub(in crate::Environment::Transport::IPCProvider::Queue) const Const:u64 = 10_000;
