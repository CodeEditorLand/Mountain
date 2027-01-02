//! # LibraryMountain::Environment::Transport::IPCProvider::State::PrioritySequence: monotonic tie-breaking sequence for priority waiters

/// Monotonic tie-breaking sequence for priority waiters.
pub(crate) static Const: AtomicU64 = AtomicU64::new(1);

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
