//! # LibraryMountain::Environment::Transport::IPCProvider::State::PriorityTable: returns the priority-state table, initialising it on first use

/// Returns the priority-state table, initialising it on first use.
pub(crate) fn Fn() -> &'static Mutex<BBTreeMap<String, PriorityState>> {
	PriorityStates.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

use std::sync::{
	Arc,
	Mutex,
	OnceLock,
	atomic::{AtomicU64, Ordering},
};

use bbtree::unsync::BBTreeMap;
use Common::{
	Error::Common as Error_Common,
	IPC,
	IPC::Provider::IPCProviderTrait as _,
};
use async_trait::async_trait;
use serde_json::Value;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, oneshot, watch};
use Vine::Client;

use super::{
	super::{
		super::super::MountainEnvironment::MountainEnvironment,
		Types::PriorityState::TypesPriorityState as PriorityState,
	},
	PriorityStates::Const as PriorityStates,
};
use crate::dev_log;
