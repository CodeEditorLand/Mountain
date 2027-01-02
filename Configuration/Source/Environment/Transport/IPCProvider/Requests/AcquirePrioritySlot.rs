//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::AcquirePrioritySlot: enqueues one waiter and awaits its granted permit

/// Enqueues one waiter and awaits its granted permit.
pub(crate) async fn Fn(
	SideCarIdentifier: &str,

	Priority: u8,
) -> Result<OwnedSemaphorePermit, Error_Common::ErrorCommon> {
	let (Sender, Receiver) = oneshot::channel();

	let Sequence = PrioritySequence.fetch_add(1, Ordering::Relaxed);

	if {
		let mut Guard = match PriorityTable().lock() {
			Ok(Guard) => Guard,

			Err(Error) => Error.into_inner(),
		};

		let State =
			Guard.entry(SideCarIdentifier.to_string()).or_insert_with(|| {
				PriorityState {
					Dispatcher: false,

					Permits: Arc::new(Semaphore::new(
						MaxConcurrentSidecarRequests,
					)),

					Queue: Vec::new(),
				}
			});

		State.Queue.push(PriorityWaiter { Grant: Sender, Priority, Sequence });

		if State.Dispatcher {
			false
		} else {
			State.Dispatcher = true;

			true
		}
	} {
		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			RunPriorityDispatcher(SideCarIdentifier.to_string()),
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");
	}

	Receiver.await.map_err(|_| {
		Error_Common::ErrorCommon::IPCError {
			Description: format!(
				"priority dispatcher for '{}' stopped before granting a slot",
				SideCarIdentifier
			),
		}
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
		Queue,
		State::{
			MaxConcurrentSidecarRequests::Const as MaxConcurrentSidecarRequests,
			PrioritySequence::Const as PrioritySequence,
			PriorityTable::Fn as PriorityTable,
		},
		Types::{
			PriorityState::TypesPriorityState as PriorityState,
			PriorityWaiter::TypesPriorityWaiter as PriorityWaiter,
		},
	},
	RunPriorityDispatcher::Fn as RunPriorityDispatcher,
};
use crate::dev_log;
