//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::SendRequestDeduplicated: leaf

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
use super::super::super::Types::DedupEntry::Struct as DedupEntry;
use super::super::super::State::DedupTable::Fn as DedupTable;
/// Runs one deduplicated request and fans its result out to every waiter.
pub(in crate::Environment::Transport::IPCProvider) async fn Fn(
	SideCarIdentifier:String,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,

	DeduplicationKey:String,
) -> Result<Value, Error_Common::Enum> {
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

			Guard.insert(MapKey.clone(), DedupEntry { Waiters:vec![Sender] });

			(Receiver, true)
		}
	};

	if ShouldRun {
		let MapKeyForTask = MapKey.clone();

		let SideCarForTask = SideCarIdentifier.clone();

		tokio::spawn(async move {
			let Outcome = SendRequestRaw(
				&SideCarForTask,
				Method,
				Parameters,
				TimeoutMilliseconds,
			)
			.await;

			let Entry = {
				let mut Guard = match DedupTable().lock() {
					Ok(Guard) => Guard,

					Err(Error) => Error.into_inner(),
				};

				Guard.remove(&MapKeyForTask)
			};

			if let Some(Entry) = Entry {
				for Waiter in Entry.Waiters {
					let _ = Waiter.send(Outcome.clone());
				}
			}
		});
	}

	Receiver.await.unwrap_or_else(|_| {
		Err(Error_Common::Enum::IPCError {
			Description:format!(
				"deduplicated request '{}' to '{}' was dropped",
				MethodForError, SideCarIdentifier
			),
		})
	})
}
