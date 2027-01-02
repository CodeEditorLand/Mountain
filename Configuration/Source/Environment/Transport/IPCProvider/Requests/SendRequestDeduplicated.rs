//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::SendRequestDeduplicated: runs one deduplicated request and fans its result out to every waiter

/// Runs one deduplicated request and fans its result out to every waiter.
pub(crate) async fn Fn(
	SideCarIdentifier: String,

	Method: String,

	Parameters: Value,

	TimeoutMilliseconds: u64,

	DeduplicationKey: String,
) -> Result<Value, Error_Common::ErrorCommon> {
	let MapKey = format!(
		"{}\u{1f}{}\u{1f}{}",
		SideCarIdentifier, Method, DeduplicationKey
	);

	let MethodForError = Method.clone();

	let (Receiver, ShouldRun) = {
		let mut Guard = match DedupTable().lock() {
			Ok(Guard) => Guard,

			Err(Error) => Error.into_inner(),
		};

		if let Some(Entry) = Guard.get_mut(&MapKey) {
			let (Sender, Receiver) = oneshot::channel();

			Entry.Waiters.push(Sender);

			(Receiver, false)
		} else {
			let (Sender, Receiver) = oneshot::channel();

			Guard.insert(MapKey.clone(), DedupEntry { Waiters: vec![Sender] });

			(Receiver, true)
		}
	};

	if ShouldRun {
		let MapKeyForTask = MapKey.clone();

		let SideCarForTask = SideCarIdentifier.clone();

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				let Outcome = SendRequestRaw(
					&SideCarForTask,
					Method,
					Parameters,
					TimeoutMilliseconds,
				)
				.await;

				if let Some(Entry) = {
					let mut Guard = match DedupTable().lock() {
						Ok(Guard) => Guard,

						Err(Error) => Error.into_inner(),
					};

					Guard.remove(&MapKeyForTask)
				} {
					for Waiter in Entry.Waiters {
						let _ = Waiter.send(Outcome.clone());
					}
				}
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");
	}

	Receiver.await.unwrap_or_else(|_| {
		Err(Error_Common::ErrorCommon::IPCError {
			Description: format!(
				"deduplicated request '{}' to '{}' was dropped",
				MethodForError, SideCarIdentifier
			),
		})
	})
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
	super::super::{
		super::super::MountainEnvironment::MountainEnvironment,
		State::DedupTable::Fn as DedupTable,
		Types::DedupEntry::TypesDedupEntry as DedupEntry,
	},
	SendRequestRaw::Fn as SendRequestRaw,
};
use crate::dev_log;
