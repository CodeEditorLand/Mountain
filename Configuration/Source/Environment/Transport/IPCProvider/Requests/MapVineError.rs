//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::MapVineError: maps a Vine error into the shared IPC error shape

/// Maps a Vine error into the shared IPC error shape.
pub(crate) fn Fn(Error: impl std::fmt::Display) -> Error_Common::ErrorCommon {
	Error_Common::ErrorCommon::IPCError { Description: Error.to_string() }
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

use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
