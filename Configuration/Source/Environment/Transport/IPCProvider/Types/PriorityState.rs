//! # LibraryMountain::Environment::Transport::IPCProvider::Types::PriorityState: leaf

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

use super::PriorityWaiter::Struct as PriorityWaiter;
use super::super::Queue;
/// Per-sidecar priority queue and its concurrency permits.
pub(in crate::Environment::Transport::IPCProvider) struct Struct {
	/// Waiting callers.
	pub(in crate::Environment::Transport::IPCProvider) Queue:Vec<PriorityWaiter>,

	/// Whether a dispatcher task is already draining `Queue`.
	pub(in crate::Environment::Transport::IPCProvider) Dispatcher:bool,

	/// Concurrency permits shared by the dispatcher and the callers.
	pub(in crate::Environment::Transport::IPCProvider) Permits:Arc<Semaphore>,
}
