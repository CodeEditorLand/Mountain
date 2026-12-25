//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Release::Fn::Fn: `extensionLock:release` handler

/// Releases the lock or queue slot held by `Arguments[0]`.
///
/// # Errors
///
/// Returns a parameter error when `requestId` is missing or not a string.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let RequestID = Request_ID(&Arguments).ok_or_else(|| {
		"extensionLock:release requires a requestId string".to_string()
	})?;

	let mut Table = Map::Fn().lock();

	for State in Table.values_mut() {
		State.Waiters.retain(|Each| Each.RequestID != RequestID);

		if State.Held.as_deref() == Some(RequestID) {
			State.Held = None;

			State.HeldWindow = None;

			GrantNext::Fn(State);
		}
	}

	Table.retain(|_, State| State.Held.is_some() || !State.Waiters.is_empty());

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New(
			"ExtensionLock:Release",
		),
	)
}

use serde_json::Value;

use super::{
	super::Table::{Lifecycle::GrantNext, Query::Map},
	Request_ID::Fn as Request_ID,
};
