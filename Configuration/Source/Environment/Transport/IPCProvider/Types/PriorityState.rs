//! # LibraryMountain::Environment::Transport::IPCProvider::Types::PriorityState: per-sidecar priority queue and its concurrency permits

/// Per-sidecar priority queue and its concurrency permits.
pub(crate) struct TypesPriorityState {
	/// Waiting callers.
	pub(crate) Queue: Vec<PriorityWaiter>,

	/// Whether a dispatcher task is already draining `Queue`.
	pub(crate) Dispatcher: bool,

	/// Concurrency permits shared by the dispatcher and the callers.
	pub(crate) Permits: Arc<Semaphore>,
}

use std::sync::{
	Arc,
	Mutex,
	OnceLock,
	atomic::{AtomicU64, Ordering},
};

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
	super::{super::super::MountainEnvironment::MountainEnvironment, Queue},
	PriorityWaiter::TypesPriorityWaiter as PriorityWaiter,
};
use crate::dev_log;
