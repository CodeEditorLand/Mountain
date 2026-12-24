//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::AcquirePrioritySlot: leaf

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

use super::super::super::State::MaxConcurrentSidecarRequests::Const as MaxConcurrentSidecarRequests;
use super::super::super::Types::PriorityWaiter::Struct as PriorityWaiter;
use super::super::super::Types::PriorityState::Struct as PriorityState;
use super::super::super::State::PrioritySequence::Const as PrioritySequence;
use super::super::super::State::PriorityTable::Fn as PriorityTable;
use super::RunPriorityDispatcher::Fn as RunPriorityDispatcher;
use super::super::super::Queue;
/// Enqueues one waiter and awaits its granted permit.
pub(in crate::Environment::Transport::IPCProvider) async fn Fn(
	SideCarIdentifier:&str,

	Priority:u8,
) -> Result<OwnedSemaphorePermit, Error_Common::Enum> {
	let (Sender, Receiver) = oneshot::channel();

	let Sequence = PrioritySequence.fetch_add(1, Ordering::Relaxed);

	let ShouldSpawn = {
		let mut Guard = match PriorityTable().lock() {
			Ok(Guard) => Guard,

			Err(Error) => Error.into_inner(),
		};

		let State =
			Guard.entry(SideCarIdentifier.to_string()).or_insert_with(|| {
				PriorityState {
					Dispatcher:false,

					Permits:Arc::new(Semaphore::new(
						MaxConcurrentSidecarRequests,
					)),

					Queue:Vec::new(),
				}
			});

		State.Queue.push(PriorityWaiter { Grant:Sender, Priority, Sequence });

		if State.Dispatcher {
			false
		} else {
			State.Dispatcher = true;

			true
		}
	};

	if ShouldSpawn {
		tokio::spawn(RunPriorityDispatcher(SideCarIdentifier.to_string()));
	}

	Receiver.await.map_err(|_| {
		Error_Common::Enum::IPCError {
			Description:format!(
				"priority dispatcher for '{}' stopped before granting a slot",
				SideCarIdentifier
			),
		}
	})
}
