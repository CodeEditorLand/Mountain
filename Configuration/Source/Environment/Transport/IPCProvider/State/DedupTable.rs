//! # LibraryMountain::Environment::Transport::IPCProvider::State::DedupTable: returns the deduplication table, initialising it on first use

/// Returns the deduplication table, initialising it on first use.
pub(crate) fn Fn() -> &'static Mutex<BBTreeMap<String, DedupEntry>> {
	DedupRequests.get_or_init(|| Mutex::new(BBTreeMap::new()))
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
		Types::DedupEntry::TypesDedupEntry as DedupEntry,
	},
	DedupRequests::Const as DedupRequests,
};
use crate::dev_log;
