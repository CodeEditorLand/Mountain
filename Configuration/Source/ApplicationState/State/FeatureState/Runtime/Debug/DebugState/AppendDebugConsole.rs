//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::AppendDebugConsole: AppendDebugConsole

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;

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

		let Snapshot = serde_json::json!({
			"lines": Lines,
			"sessionId": SessionID,
		});

		let _ = self.DebugConsoles.insert(Key, Snapshot.clone());

		Snapshot
	}
}
