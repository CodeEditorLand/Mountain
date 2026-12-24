//! # LibraryMountain::Environment::Transport::IPCProvider::State::DedupTable: leaf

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

use super::super::Types::DedupEntry::Struct as DedupEntry;
use super::DedupRequests::Const as DedupRequests;
/// Returns the deduplication table, initialising it on first use.
pub(in crate::Environment::Transport::IPCProvider) fn Fn() -> &'static Mutex<HashMap<String, DedupEntry>> {
	DedupRequests.get_or_init(|| Mutex::new(HashMap::new()))
}
