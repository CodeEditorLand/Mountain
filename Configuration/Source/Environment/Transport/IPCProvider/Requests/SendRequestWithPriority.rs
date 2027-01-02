//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::SendRequestWithPriority: acquires a priority slot, runs the request and releases the slot on every exit path

/// Acquires a priority slot, runs the request and releases the slot on every
/// exit path.
pub(crate) async fn Fn(
	SideCarIdentifier: &str,

	Method: String,

	Parameters: Value,

	TimeoutMilliseconds: u64,

	Priority: u8,
) -> Result<Value, Error_Common::ErrorCommon> {
	let Permit = AcquirePrioritySlot(SideCarIdentifier, Priority).await?;

	let Outcome = SendRequestRaw(
		SideCarIdentifier,
		Method,
		Parameters,
		TimeoutMilliseconds,
	)
	.await;

	drop(Permit);

	Outcome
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

use super::{
	super::super::super::super::MountainEnvironment::MountainEnvironment,
	AcquirePrioritySlot::Fn as AcquirePrioritySlot,
	SendRequestRaw::Fn as SendRequestRaw,
};
use crate::dev_log;
