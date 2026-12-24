//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::WarnIfSlow: leaf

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
use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
/// Logs a slow-request warning when `ElapsedMilliseconds` is at least 250.
pub(in crate::Environment::Transport::IPCProvider) fn Fn(SideCarIdentifier:&str, Method:&str, ElapsedMilliseconds:u64) {
	if ElapsedMilliseconds >= 250 {
		dev_log!(
			"ipc",
			"slow sidecar request '{}' on '{}' took {} ms",
			Method,
			SideCarIdentifier,
			ElapsedMilliseconds
		);
	}
}
