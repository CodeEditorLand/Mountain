//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Release::Fn::Fn: `extensionLock:release` handler

/// Releases the lock or queue slot held by `Arguments[0]`.
///
/// # Errors
///
/// Returns a parameter error when `requestId` is missing or not a string.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let RequestID = Request_ID(&Arguments).ok_or_else(|| {
		"extensionLock:release requires a requestId string".to_string()
	})?;

	#[cfg(not(feature = "ReactorExtensionLock"))]
	{
		let mut Table = Map::Fn().lock();

		for State in Table.values_mut() {
			State.Waiters.retain(|Each| Each.RequestID != RequestID);

			if State.Held.as_deref() == Some(RequestID) {
				State.Held = None;

				State.HeldWindow = None;

				GrantNext::Fn(State);
			}
		}

		*Table = std::mem::take(&mut *Table)
			.into_iter()
			.filter(|(_, State)| {
				State.Held.is_some() || !State.Waiters.is_empty()
			})
			.collect();

		Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"ExtensionLock:Release",
			),
		)
	}

	#[cfg(feature = "ReactorExtensionLock")]
	{
		use tokio::sync::oneshot;

		use crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::{
			Command::Command as LockCommand,
			Runtime,
		};

		let Actors = Runtime::AllActors().await;

		let mut Pending = Vec::with_capacity(Actors.len());

		for Actor in Actors {
			let (Reply, Response) = oneshot::channel();

			if Actor
				.send(LockCommand::Release {
					request: RequestID.to_string(),
					reply: Reply,
				})
				.await
				.is_ok()
			{
				Pending.push(Response);
			}
		}

		// Await every actor's acknowledgement so a release that returns has
		// already freed the lock and granted the next waiter, matching the
		// default synchronous handler.
		for Response in Pending {
			let _ = Response.await;
		}

		Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"ExtensionLock:Release",
			),
		)
	}
}

use serde_json::Value;

use super::{
	super::Table::{Lifecycle::GrantNext, Query::Map},
	Request_ID::Fn as Request_ID,
};
