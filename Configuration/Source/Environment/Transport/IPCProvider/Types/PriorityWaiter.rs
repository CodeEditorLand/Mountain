//! # LibraryMountain::Environment::Transport::IPCProvider::Types::PriorityWaiter: leaf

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
/// One caller waiting for a priority-scheduled sidecar slot.
pub(in crate::Environment::Transport::IPCProvider) struct Struct {
	/// Lower numbers are served first.
	pub(in crate::Environment::Transport::IPCProvider) Priority:u8,

	/// Arrival order, used to break ties.
	pub(in crate::Environment::Transport::IPCProvider) Sequence:u64,

	/// Receives the owned permit when the dispatcher grants the slot.
	pub(in crate::Environment::Transport::IPCProvider) Grant:oneshot::Sender<OwnedSemaphorePermit>,
}
