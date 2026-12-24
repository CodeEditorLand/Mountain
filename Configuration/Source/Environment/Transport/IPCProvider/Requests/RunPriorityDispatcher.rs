//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::RunPriorityDispatcher: leaf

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

use super::super::super::State::PriorityTable::Fn as PriorityTable;
use super::super::super::Queue;
/// Grants priority waiters for one sidecar an owned permit in priority order.
pub(in crate::Environment::Transport::IPCProvider) async fn Fn(SideCarIdentifier:String) {
	loop {
		let (Index, Permits) = {
			let mut Guard = match PriorityTable().lock() {
				Ok(Guard) => Guard,

				Err(Error) => Error.into_inner(),
			};

			let Some(State) = Guard.get_mut(&SideCarIdentifier) else {
				break;
			};

			if State.Queue.is_empty() {
				State.Dispatcher = false;

				break;
			}

			let Index = State
				.Queue
				.iter()
				.enumerate()
				.min_by_key(|(_, Waiter)| (Waiter.Priority, Waiter.Sequence))
				.map(|(Index, _)| Index)
				.unwrap_or(0);

			(Index, State.Permits.clone())
		};

		let Permit = match Permits.acquire_owned().await {
			Ok(Permit) => Permit,

			Err(_) => break,
		};

		let Waiter = {
			let mut Guard = match PriorityTable().lock() {
				Ok(Guard) => Guard,

				Err(Error) => Error.into_inner(),
			};

			match Guard.get_mut(&SideCarIdentifier) {
				Some(State) if Index < State.Queue.len() => {
					Some(State.Queue.remove(Index))
				},

				_ => None,
			}
		};

		match Waiter {
			Some(Waiter) => {
				let _ = Waiter.Grant.send(Permit);
			},

			None => {
				drop(Permit);
			},
		}
	}

	if let Ok(mut Guard) = PriorityTable().lock() {
		if let Some(State) = Guard.get_mut(&SideCarIdentifier) {
			State.Dispatcher = false;
		}
	}
}
