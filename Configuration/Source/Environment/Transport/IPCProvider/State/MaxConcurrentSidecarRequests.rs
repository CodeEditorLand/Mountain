//! # LibraryMountain::Environment::Transport::IPCProvider::State::MaxConcurrentSidecarRequests: maximum number of concurrent priority-scheduled requests per sidecar

/// Maximum number of concurrent priority-scheduled requests per sidecar.
pub(crate) const Const: usize = 8;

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
