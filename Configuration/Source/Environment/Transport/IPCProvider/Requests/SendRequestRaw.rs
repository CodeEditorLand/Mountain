//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::SendRequestRaw: leaf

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

use super::super::Diagnostics::MapVineError::Fn as MapVineError;
/// Sends one plain request to `SideCarIdentifier`, mapping the transport error.
pub(in crate::Environment::Transport::IPCProvider) async fn Fn(
	SideCarIdentifier:&str,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,
) -> Result<Value, Error_Common::Enum> {
	Client::Dispatch::SendRequest::Fn(
		SideCarIdentifier,
		Method,
		Parameters,
		TimeoutMilliseconds,
	)
	.await
	.map_err(|Error| MapVineError(Error))
}
