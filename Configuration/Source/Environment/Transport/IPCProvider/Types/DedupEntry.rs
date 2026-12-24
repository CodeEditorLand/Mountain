//! # LibraryMountain::Environment::Transport::IPCProvider::Types::DedupEntry: leaf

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
/// One in-flight deduplicated request and its waiting callers.
pub(in crate::Environment::Transport::IPCProvider) struct Struct {
	/// One-shot senders for every caller waiting on this request.
	pub(in crate::Environment::Transport::IPCProvider) Waiters:Vec<oneshot::Sender<Result<Value, Error_Common::Enum>>>,
}
