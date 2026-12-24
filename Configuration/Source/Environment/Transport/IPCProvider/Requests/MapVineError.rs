//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::MapVineError: leaf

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
/// Maps a Vine error into the shared IPC error shape.
pub(in crate::Environment::Transport::IPCProvider) fn Fn(Error:impl std::fmt::Display) -> Error_Common::Enum {
	Error_Common::Enum::IPCError { Description:Error.to_string() }
}
