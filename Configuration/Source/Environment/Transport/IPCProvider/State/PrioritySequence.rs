//! # LibraryMountain::Environment::Transport::IPCProvider::State::PrioritySequence: leaf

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
/// Monotonic tie-breaking sequence for priority waiters.
pub(in crate::Environment::Transport::IPCProvider) static Const:AtomicU64 = AtomicU64::new(1);
