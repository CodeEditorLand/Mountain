//! # LibraryMountain::Environment::Transport::IPCProvider::State::PriorityTable: leaf

use std::{
	collections::HashMap,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};
use Common::{Error::Common as Error_Common, IPC, IPC::Provider::Trait as _};
use async_trait::async_trait;
use serde_json::Value;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, oneshot, watch};
use Vine::Client;
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

use super::super::Types::PriorityState::Struct as PriorityState;
use super::PriorityStates::Const as PriorityStates;
/// Returns the priority-state table, initialising it on first use.
pub(in crate::Environment::Transport::IPCProvider) fn Fn() -> &'static Mutex<HashMap<String, PriorityState>> {
	PriorityStates.get_or_init(|| Mutex::new(HashMap::new()))
}
