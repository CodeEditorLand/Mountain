//! # LibraryMountain::Environment::Transport::IPCProvider::Types::PriorityWaiter: one caller waiting for a priority-scheduled sidecar slot

/// One caller waiting for a priority-scheduled sidecar slot.
pub(crate) struct TypesPriorityWaiter {
	/// Lower numbers are served first.
	pub(crate) Priority: u8,

	/// Arrival order, used to break ties.
	pub(crate) Sequence: u64,

	/// Receives the owned permit when the dispatcher grants the slot.
	pub(crate) Grant: oneshot::Sender<OwnedSemaphorePermit>,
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

use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
