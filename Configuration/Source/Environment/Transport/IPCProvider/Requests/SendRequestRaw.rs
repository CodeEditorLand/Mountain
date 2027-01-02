//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::SendRequestRaw: sends one plain request to `SideCarIdentifier`, mapping the transport error

/// Sends one plain request to `SideCarIdentifier`, mapping the transport error.
pub(crate) async fn Fn(
	SideCarIdentifier: &str,

	Method: String,

	Parameters: Value,

	TimeoutMilliseconds: u64,
) -> Result<Value, Error_Common::ErrorCommon> {
	Client::Dispatch::SendRequest::Fn(
		SideCarIdentifier,
		Method,
		Parameters,
		TimeoutMilliseconds,
	)
	.await
	.map_err(|Error| MapVineError(Error))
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

use super::super::{
	super::super::super::MountainEnvironment::MountainEnvironment,
	Diagnostics::MapVineError::Fn as MapVineError,
};
use crate::dev_log;
