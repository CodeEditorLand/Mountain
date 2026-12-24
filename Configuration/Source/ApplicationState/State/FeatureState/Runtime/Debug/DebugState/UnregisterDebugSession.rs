//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::UnregisterDebugSession: UnregisterDebugSession

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::Struct as DebugSessionEntry;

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

				let FocusedSession = Stack
					.as_ref()
					.and_then(|Item| Item.get("sessionId"))
					.and_then(serde_json::Value::as_str)
					.map(str::to_string);

				if FocusedSession.as_deref() == Some(SessionID) {
					*Stack = None;
				}
			}
		}

		Removed
	}
}
