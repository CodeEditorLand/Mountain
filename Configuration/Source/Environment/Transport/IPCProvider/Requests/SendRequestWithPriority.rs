//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::SendRequestWithPriority: leaf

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

use super::SendRequestRaw::Fn as SendRequestRaw;
use super::AcquirePrioritySlot::Fn as AcquirePrioritySlot;
/// Acquires a priority slot, runs the request and releases the slot on every
/// exit path.
pub(in crate::Environment::Transport::IPCProvider) async fn Fn(
	SideCarIdentifier:&str,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,

	Priority:u8,
) -> Result<Value, Error_Common::Enum> {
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
