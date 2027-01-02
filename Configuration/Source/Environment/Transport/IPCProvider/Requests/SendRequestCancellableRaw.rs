//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::SendRequestCancellableRaw: sends one cancellable request to `SideCarIdentifier`

/// Sends one cancellable request to `SideCarIdentifier`.
pub(crate) async fn Fn(
	SideCarIdentifier: &str,

	Method: String,

	Parameters: Value,

	TimeoutMilliseconds: u64,

	CancelSignal: watch::Receiver<bool>,
) -> (Result<Value, Error_Common::ErrorCommon>, &'static str) {
	match Client::Dispatch::SendRequest::Cancellable::Fn(
		SideCarIdentifier,
		Method,
		Parameters,
		TimeoutMilliseconds,
		CancelSignal,
	)
	.await
	{
		Ok(Value) => (Ok(Value), "ok"),

		Err(Vine::Error::VineError::ErrorVineError::RequestCanceled {
			..
		}) => {
			(
				Err(Error_Common::ErrorCommon::IPCError {
					Description: "request was cancelled by the caller".into(),
				}),
				"cancelled",
			)
		},

		Err(Error) => (Err(MapVineError(Error)), "error"),
	}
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
