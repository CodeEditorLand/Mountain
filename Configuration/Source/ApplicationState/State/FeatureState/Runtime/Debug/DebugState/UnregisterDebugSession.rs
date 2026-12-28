//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::UnregisterDebugSession: UnregisterDebugSession

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Removes a session from the registry. Dropping the returned entry's
	/// `StdinSender` triggers the adapter-spawn drain tasks to wind down
	/// (their `recv()` returns `None`) which closes the adapter stdin and
	/// the adapter shuts itself down.
	pub fn UnregisterDebugSession(
		&self,

		SessionID:&str,
	) -> Option<DebugSessionEntry> {
		let Removed = self.DebugSessions.remove(SessionID);

		if Removed.is_some() {
			// The session's console buffer is owned by the session lifecycle;
			// drop it together with the session so closed sessions do not leak
			// their retained lines.
			let _ = self.DebugConsoles.remove(SessionID);

			{
				let mut Guard = self.ActiveDebugSessionID.lock();

				if Guard.as_deref() == Some(SessionID) {
					*Guard = None;

					let mut Remaining:Vec<String> =
						self.GetAllDebugSessions().keys().cloned().collect();

					Remaining.sort();

					if let Some(Next) = Remaining.first() {
						*Guard = Some(Next.clone());
					}
				}
			}

			{
				let mut Stack = self.ActiveStackItem.lock();

				if Stack
					.as_ref()
					.and_then(|Item| Item.get("sessionId"))
					.and_then(serde_json::Value::as_str)
					.map(str::to_string)
					.as_deref()

					== Some(SessionID)

				{
					*Stack = None;
				}
			}
		}

		Removed
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Removes a session from the registry. Dropping the returned entry's
	/// `StdinSender` triggers the adapter-spawn drain tasks to wind down
	/// (their `recv()` returns `None`) which closes the adapter stdin and
	/// the adapter shuts itself down.
	pub async fn UnregisterDebugSession(
		&self,

		SessionID:&str,
	) -> Option<DebugSessionEntry> {
		self.Sessions.UnregisterSession(SessionID).await
	}
}

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugSessionEntry::Struct as DebugSessionEntry,
		DebugState::Struct,
	},
	dev_log,
};
