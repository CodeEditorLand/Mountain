//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::AppendDebugConsole: AppendDebugConsole

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Appends one line to `SessionID`'s debug console buffer and returns the
	/// updated `{ sessionId, lines }` snapshot.
	pub fn AppendDebugConsole(
		&self,

		SessionID:&str,

		Category:&str,

		Output:&str,
	) -> serde_json::Value {
		let Key = SessionID.to_string();

		let mut Lines:Vec<serde_json::Value> = self
			.DebugConsoles
			.read(&Key, |_, Entry| {
				Entry
					.get("lines")
					.and_then(serde_json::Value::as_array)
					.cloned()
			})
			.flatten()
			.unwrap_or_default();

		Lines.push(serde_json::json!({
			"category": Category,
			"output": Output,
		}));

		// Keep the per-session buffer bounded: evict the oldest lines beyond
		// the retention cap after every append.
		let Max = super::MaxRetainedConsoleLines::Value;

		if Lines.len() > Max {
			let Excess = Lines.len() - Max;

			Lines.drain(0..Excess);
		}

		let Snapshot = serde_json::json!({
			"lines": Lines,
			"sessionId": SessionID,
		});

		let _ = self.DebugConsoles.insert(Key, Snapshot.clone());

		Snapshot
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Appends one line to `SessionID`'s debug console buffer and returns the
	/// updated `{ sessionId, lines }` snapshot.
	pub async fn AppendDebugConsole(
		&self,

		SessionID:&str,

		Category:&str,

		Output:&str,
	) -> serde_json::Value {
		self.Sessions.AppendConsole(SessionID, Category, Output).await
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
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct,
	dev_log,
};
