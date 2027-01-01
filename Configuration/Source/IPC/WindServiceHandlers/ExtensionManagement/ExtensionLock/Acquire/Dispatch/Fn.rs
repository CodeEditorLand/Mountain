//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Dispatch::Fn: extensionLock acquire handler

/// Acquires the extension lock or waits until it is handed over.
///
/// # Errors
///
/// Returns a parameter error when `requestId` or `extensionId` is missing or
/// not a string, or when the waiter's channel is closed.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let (WindowID, RequestID, ExtensionID) =
		match super::super::Lookup::Request_Triple::Fn(&Arguments) {
			Some((WindowID, RequestID, ExtensionID)) => {
				(WindowID, RequestID.to_string(), ExtensionID.to_string())
			},

			None => {
				return Err(
					"extensionLock:acquire requires requestId and extensionId \
				 strings"
						.to_string(),
				);
			},
		};

	#[cfg(not(feature = "ReactorExtensionLock"))]
	{
		let Receiver = {
			let mut Table = Map::Fn().lock();

			let State = Table.entry(ExtensionID.clone()).or_insert_with(
				ExtensionState::ContractExtensionState::default,
			);

			if State.Held.is_none() {
				State.Held = Some(RequestID.clone());

				State.HeldWindow = WindowID.clone();

				return Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"ExtensionLock:Acquire",
					),
				);
			}

			let (Sender, Receiver) = oneshot::channel();

			State.Waiters.push_back(Waiter::ContractWaiterRow {
				RequestID: RequestID.clone(),
				WindowID: WindowID.clone(),
				Sender,
			});

			Receiver
		};

		let mut Pending =
			Guard::ContractGuardRow { ExtensionID, RequestID, Armed: true };

		match Receiver.await {
			Ok(()) => {
				Pending.Armed = false;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"ExtensionLock:Acquire",
					),
				)
			},

			Err(_) => {
				Pending.Armed = false;

				Err("extension lock request was cancelled".to_string())
			},
		}
	}

	#[cfg(feature = "ReactorExtensionLock")]
	{
		use crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::{
			Command::{Command as LockCommand, Grant},
			Runtime,
		};

		let Actor = Runtime::ActorFor(&ExtensionID).await?;

		let (Reply, Response) = oneshot::channel();

		if Actor
			.send(LockCommand::Acquire {
				window: WindowID.clone(),
				request: RequestID.clone(),
				extension: ExtensionID.clone(),
				reply: Reply,
			})
			.await
			.is_err()
		{
			return Err(
				"extension lock reactor is not accepting commands".to_string()
			);
		}

		// Armed before awaiting the grant reply: dropping this future while
		// queued or after the actor granted (but before it was observed) sends
		// the synchronous cleanup command to the owning actor.
		let mut Pending = Guard::ContractGuardRow {
			ExtensionID,

			RequestID,

			Actor,

			Armed: true,
		};

		match Response.await {
			Ok(Grant::Granted) => {
				Pending.Armed = false;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"ExtensionLock:Acquire",
					),
				)
			},

			Err(_) => {
				Pending.Armed = false;

				Err("extension lock request was cancelled".to_string())
			},
		}
	}
}

use serde_json::{Value, json};

use tokio::sync::oneshot;

use super::super::Contract::Guard;

use crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::{
	Contract::{ExtensionState, Waiter},
	Query::Map,
};
