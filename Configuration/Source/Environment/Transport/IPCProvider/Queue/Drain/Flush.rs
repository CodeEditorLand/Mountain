//! # LibraryMountain::Environment::Transport::IPCProvider::Queue::Drain::Flush: waits for the sidecar connection, then drains the queue in order

/// Waits for the sidecar connection, then drains the queue in order.
pub(crate) async fn Fn(SideCarIdentifier: String) {
	if !Client::Connection::WaitForClientConnection::Fn(
		&SideCarIdentifier,
		WaitBudgetMilliseconds,
	)
	.await
	{
		let Dropped = DropQueue(&SideCarIdentifier);

		if Dropped > 0 {
			dev_log!(
				"ipc",
				"warn: sidecar '{}' did not connect within {} ms; dropped {} \
				 queued notification(s)",
				SideCarIdentifier,
				WaitBudgetMilliseconds,
				Dropped
			);
		}

		return;
	}

	loop {
		match PopFront(&SideCarIdentifier) {
			None => {
				break;
			},

			Some((Method, Parameters)) => {
				match Client::Dispatch::SendNotification::Fn(
					SideCarIdentifier.clone(),
					Method.clone(),
					Parameters,
				)
				.await
				{
					Ok(()) => {},

					Err(Error) => {
						dev_log!(
							"ipc",
							"warn: queued notification '{}' to '{}' failed: {}",
							Method,
							SideCarIdentifier,
							Error
						);
					},
				}
			},
		}
	}
}

use std::{
	collections::VecDeque,
	sync::{Mutex, OnceLock},
};

use serde_json::Value;
use Vine::Client;

use crate::dev_log;
use super::{
	super::State::WaitBudgetMilliseconds::Const as WaitBudgetMilliseconds,
	DropQueue::Fn as DropQueue,
	PopFront::Fn as PopFront,
};
