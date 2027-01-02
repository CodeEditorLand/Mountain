//! # LibraryMountain::Environment::Transport::IPCProvider::State::PriorityStates: process-wide per-sidecar priority state

/// Process-wide per-sidecar priority state.
pub(crate) static Const: OnceLock<Mutex<BBTreeMap<String, PriorityState>>> =
	OnceLock::new();

use std::sync::{
	Arc,
	Mutex,
	OnceLock,
	atomic::{AtomicU64, Ordering},
};

use bbtree::unsync::BBTreeMap;
use Common::{
	Error::Common as Error_Common,
	IPC,
	IPC::Provider::IPCProviderTrait as _,
};
use async_trait::async_trait;
use serde_json::Value;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, oneshot, watch};
use Vine::Client;

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Types::PriorityState::TypesPriorityState as PriorityState,
};
use crate::dev_log;
