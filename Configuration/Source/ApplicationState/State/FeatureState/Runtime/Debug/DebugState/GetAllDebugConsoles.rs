//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetAllDebugConsoles: GetAllDebugConsoles

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Returns every recorded debug console snapshot.
	pub fn GetAllDebugConsoles(&self) -> Vec<serde_json::Value> {
		self.DebugConsoles
			.range_cloned::<String, _>(..)
			.map(|(_, Entry)| Entry)
			.collect()
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Returns every recorded debug console snapshot.
	pub fn GetAllDebugConsoles(&self) -> Vec<serde_json::Value> {
		self.Sessions
			.Read(|Snapshot| Snapshot.DebugConsoles.values().cloned().collect())
	}
}

use std::sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::DebugDebugStateRow,
	dev_log,
};
