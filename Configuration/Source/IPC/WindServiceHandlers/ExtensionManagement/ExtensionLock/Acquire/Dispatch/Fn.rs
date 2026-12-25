//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Dispatch::Fn: extensionLock acquire handler

/// Acquires the extension lock or waits until it is handed over.
///
/// # Errors
///
/// Returns a parameter error when `requestId` or `extensionId` is missing or
/// not a string, or when the waiter's channel is closed.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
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

	let Receiver = {
		let mut Table = Map::Fn().lock();

		let State = Table
			.entry(ExtensionID.clone())
			.or_insert_with(ExtensionState::Struct::default);

		if State.Held.is_none() {
			State.Held = Some(RequestID.clone());

			State.HeldWindow = WindowID.clone();

			return Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"ExtensionLock:Acquire",
				),
			);
		}

		let (Sender, Receiver) = oneshot::channel();

		State.Waiters.push_back(Waiter::Struct {
			RequestID:RequestID.clone(),
			WindowID:WindowID.clone(),
			Sender,
		});

		Receiver
	};

	let mut Pending = Guard::Struct { ExtensionID, RequestID, Armed:true };

	match Receiver.await {
		Ok(()) => {
			Pending.Armed = false;

			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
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

use serde_json::{Value, json};

use tokio::sync::oneshot;

use super::super::Contract::Guard;

use crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::{
	Contract::{ExtensionState, Waiter},
	Query::Map,
};
