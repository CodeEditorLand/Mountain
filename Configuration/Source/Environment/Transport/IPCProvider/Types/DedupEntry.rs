//! # LibraryMountain::Environment::Transport::IPCProvider::Types::DedupEntry: one in-flight deduplicated request and its waiting callers

/// One in-flight deduplicated request and its waiting callers.
pub(crate) struct TypesDedupEntry {
	/// One-shot senders for every caller waiting on this request.
	pub(crate) Waiters:
		Vec<oneshot::Sender<Result<Value, Error_Common::ErrorCommon>>>,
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
