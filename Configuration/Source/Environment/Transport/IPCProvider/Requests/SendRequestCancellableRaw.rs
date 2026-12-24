//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::SendRequestCancellableRaw: leaf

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
/// Sends one cancellable request to `SideCarIdentifier`.
pub(in crate::Environment::Transport::IPCProvider) async fn Fn(
	SideCarIdentifier:&str,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,

	CancelSignal:watch::Receiver<bool>,
) -> (Result<Value, Error_Common::Enum>, &'static str) {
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

		Err(Vine::Error::VineError::Enum::RequestCanceled { .. }) => {
			(
				Err(Error_Common::Enum::IPCError {
					Description:"request was cancelled by the caller".into(),
				}),
				"cancelled",
			)
		},

		Err(Error) => (Err(MapVineError(Error)), "error"),
	}
}
